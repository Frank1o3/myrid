// @ts-check

/** @param {() => void} callback @param {unknown[]} errors */
export function captureError(callback, errors) {
  try {
    callback();
  } catch (error) {
    errors.push(error);
  }
}

/**
 * Route an error to the nearest owner boundary. A boundary that throws hands
 * its replacement error to the next parent boundary.
 *
 * @param {import("./context.js").OwnerNode | null} owner
 * @param {unknown} error
 * @returns {{handled: boolean, error: unknown}}
 */
export function routeError(owner, error) {
  let current = owner;
  let routedError = error;
  while (current !== null) {
    if (current.kind === "owner" && current.errorHandler !== undefined) {
      try {
        current.errorHandler(routedError);
        return { handled: true, error: routedError };
      } catch (boundaryError) {
        routedError = boundaryError;
      }
    }
    current = current.owner;
  }
  return { handled: false, error: routedError };
}

/** @param {unknown[]} errors @param {string} message */
export function throwCaptured(errors, message) {
  if (errors.length === 1) throw errors[0];
  if (errors.length > 1) throw new AggregateError(errors, message);
}
