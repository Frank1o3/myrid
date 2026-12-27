// @ts-check

import { effect, insert, listen, onCleanup, signal } from "@myrid/runtime";

/**
 * Prevent a native navigation and run synchronous or asynchronous submit work.
 * Pending state and submission errors stay local to the form element.
 *
 * @param {{onSubmit: (form: HTMLFormElement, event: SubmitEvent) => void | Promise<void>, onError?: (error: unknown) => void, children?: import("@myrid/runtime").MyridChildren, className?: string}} props
 */
export function Form(props) {
  if (typeof props.onSubmit !== "function")
    throw new TypeError("Form requires an onSubmit callback.");
  const form = document.createElement("form");
  form.className = props.className
    ? `myrid-form ${props.className}`
    : "myrid-form";
  const pending = signal(false);
  const error = signal(/** @type {unknown} */ (undefined));
  if (props.children !== undefined) insert(form, () => props.children);
  const failure = document.createElement("p");
  failure.className = "myrid-form__error";
  failure.setAttribute("role", "alert");
  failure.textContent = "Submission failed. Please try again.";
  failure.hidden = true;
  form.appendChild(failure);
  listen(form, "submit", (event) => {
    event.preventDefault();
    if (pending.get()) return;
    pending.set(true);
    error.set(undefined);
    Promise.resolve()
      .then(() => props.onSubmit(form, /** @type {SubmitEvent} */ (event)))
      .catch((reason) => {
        error.set(reason);
        props.onError?.(reason);
      })
      .finally(() => pending.set(false));
  });
  const stopPending = effect(() => {
    form.setAttribute("aria-busy", String(pending.get()));
    if (pending.get()) form.setAttribute("data-pending", "");
    else form.removeAttribute("data-pending");
  });
  const stopError = effect(() => {
    const current = error.get();
    failure.hidden = current === undefined;
    if (current === undefined) form.removeAttribute("data-error");
    else form.setAttribute("data-error", "");
  });
  onCleanup(() => {
    stopPending();
    stopError();
  });
  return form;
}
