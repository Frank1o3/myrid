// @ts-check

/** @param {() => void} callback @param {unknown[]} errors */
export function captureError(callback, errors) {
  try {
    callback();
  } catch (error) {
    errors.push(error);
  }
}

/** @param {unknown[]} errors @param {string} message */
export function throwCaptured(errors, message) {
  if (errors.length === 1) throw errors[0];
  if (errors.length > 1) throw new AggregateError(errors, message);
}
