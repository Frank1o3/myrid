// @ts-check

/** @typedef {import("./internals.js").ViewTransition} ViewTransition */
/** @typedef {import("../types/index.d.ts").RouteLocation} RouteLocation */

/** @param {ViewTransition[]} transitions @param {(error: unknown, location?: RouteLocation) => void} report @param {RouteLocation} location */
export function rollbackTransitions(transitions, report, location) {
  for (const transition of transitions.reverse()) {
    try {
      transition.rollback();
    } catch (error) {
      report(error, location);
    }
  }
}

/** @param {ViewTransition[]} transitions @param {(error: unknown, location?: RouteLocation) => void} report @param {RouteLocation} location */
export function commitTransitions(transitions, report, location) {
  for (const transition of transitions) {
    try {
      transition.commit();
    } catch (error) {
      report(error, location);
    }
  }
}
