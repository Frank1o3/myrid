// @ts-check

import {
  createChildren,
  createOwner,
  onCleanup,
  renderComponent,
} from "@myrid/runtime";

import { handleDocumentClick } from "./clicks.js";
import { routerInternals } from "./internals.js";
import { routeFor } from "./matching.js";
import { commitTransitions } from "./transitions.js";

/** @typedef {import("./internals.js").RouterInternal} RouterInternal */
/** @typedef {import("./internals.js").ViewPreparer} ViewPreparer */
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */

/**
 * Render and replace only the active route subtree. The shell that contains this component stays
 * mounted across transitions.
 *
 * @param {{router: import("../types/index.d.ts").Router, id?: string, className?: string}} props
 * @returns {HTMLElement}
 */
export function RouterView(props) {
  const internals = routerInternals.get(props.router);
  if (internals === undefined) {
    throw new TypeError("RouterView expects a router created by createRouter.");
  }
  const host = document.createElement("div");
  host.setAttribute("data-myrid-router-view", "");
  if (props.id !== undefined) host.id = props.id;
  if (props.className !== undefined) host.className = props.className;
  /** @type {ReturnType<typeof createOwner> | undefined} */
  let activeOwner;

  /** @type {ViewPreparer} */
  const prepare = (location) => {
    /** @type {Node | undefined} */
    let routeNode;
    let nextOwner;
    try {
      nextOwner = createOwner((scope) => {
        const route = routeFor(internals.routes, location);
        let rendered;
        if (location.status !== "matched" || route === undefined) {
          if (internals.notFound !== undefined) {
            rendered = renderComponent(internals.notFound, location);
          } else {
            const notFound = document.createElement("p");
            notFound.setAttribute("role", "status");
            notFound.textContent = "Not found";
            rendered = notFound;
          }
        } else {
          const component = internals.loaded.get(route.path) ?? route.component;
          if (component === undefined) {
            throw new TypeError(`Route '${route.path}' has no loaded component.`);
          }
          /** @param {number} index @returns {Node} */
          const renderAt = (index) => {
            if (index === route.layouts.length) {
              return renderComponent(component, location);
            }
            const layout = route.layouts[index];
            const children = createChildren((parent) => {
              parent.appendChild(renderAt(index + 1));
            });
            return renderComponent(layout, { ...location, children });
          };
          rendered = renderAt(0);
        }
        if (!(rendered instanceof Node)) {
          throw new TypeError("Myrid route component must return a DOM Node.");
        }
        if (
          !(rendered instanceof DocumentFragment) &&
          rendered.parentNode !== null
        ) {
          throw new TypeError(
            "Myrid route component must return a detached DOM Node.",
          );
        }
        const stagedFragment = document.createDocumentFragment();
        stagedFragment.appendChild(rendered);
        routeNode = stagedFragment;
        const nodes = [...stagedFragment.childNodes];
        scope.onCleanup(() => {
          for (const node of nodes) node.parentNode?.removeChild(node);
        });
      });
    } catch (error) {
      props.router.reportError(error, location);
      return false;
    }
    if (routeNode === undefined) {
      nextOwner.dispose();
      props.router.reportError(
        new Error("Router route preparation returned no DOM node."),
        location,
      );
      return false;
    }
    const preparedNode = routeNode;

    let settled = false;
    return {
      commit() {
        if (settled) return;
        settled = true;
        const previous = activeOwner;
        host.replaceChildren(preparedNode);
        activeOwner = nextOwner;
        if (previous !== undefined) {
          try {
            previous.dispose();
          } catch (error) {
            props.router.reportError(error, location);
          }
        }
      },
      rollback() {
        if (settled) return;
        settled = true;
        nextOwner.dispose();
      },
    };
  };

  internals.views.add(prepare);
  if (internals.listenerController === undefined) {
    internals.syncLocation();
    const controller = new AbortController();
    internals.listenerController = controller;
    window.addEventListener(
      "popstate",
      (event) => {
        internals.handlePopState(event);
      },
      { signal: controller.signal },
    );
    document.addEventListener(
      "click",
      (event) => {
        handleDocumentClick(
          /** @type {MouseEvent} */ (event),
          props.router,
          internals,
        );
      },
      { signal: controller.signal },
    );
  }
  if (internals.initialization.done) {
    const transition = prepare(props.router.current());
    if (transition !== false) transition.commit();
  } else if (internals.initialization.pending === undefined) {
    const initialLocation = props.router.current();
    if (internals.locationRequiresAsync(initialLocation)) {
      const { request, controller } = internals.beginAsyncNavigation(
        initialLocation,
        initialLocation,
      );
      /** @type {Promise<void>} */
      let initialLoad;
      initialLoad = internals
        .resolveLocation(initialLocation, initialLocation, controller.signal)
        .then((resolved) => {
          if (request !== internals.navigationState.value || resolved === false)
            return;
          const prepared = internals.prepareViews(resolved);
          if (prepared !== false) {
            commitTransitions(
              prepared.transitions,
              props.router.reportError,
              resolved,
            );
            internals.initialization.done = true;
          }
        })
        .catch(
          /** @param {unknown} error */ (error) => {
            if (
              request === internals.navigationState.value &&
              !controller.signal.aborted
            )
              props.router.reportError(error, initialLocation);
          },
        )
        .finally(() => {
          internals.finishAsyncNavigation(
            request,
            controller,
            initialLocation,
            initialLocation,
          );
          if (internals.initialization.pending === initialLoad) {
            internals.initialization.pending = undefined;
          }
        });
      internals.initialization.pending = initialLoad;
    } else {
      const prepared = internals.prepareViews(initialLocation);
      if (prepared !== false) {
        commitTransitions(
          prepared.transitions,
          props.router.reportError,
          initialLocation,
        );
        internals.initialization.done = true;
      }
    }
  }
  onCleanup(() => {
    internals.views.delete(prepare);
    if (internals.views.size === 0) {
      internals.listenerController?.abort();
      internals.listenerController = undefined;
    }
    activeOwner?.dispose();
    activeOwner = undefined;
  });
  return host;
}

