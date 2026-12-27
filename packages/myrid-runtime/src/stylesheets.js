// @ts-check

/** @type {Map<string, Promise<void>>} */
const stylesheetLoads = new Map();

/** @template T @param {readonly string[]} stylesheets @param {() => Promise<T>} loadModule @returns {Promise<T>} */
export function loadModuleWithStyles(stylesheets, loadModule) {
  const stylePromise = Promise.all(stylesheets.map(loadStylesheet));
  const modulePromise = loadModule();
  return Promise.all([stylePromise, modulePromise]).then(
    ([, module]) => module,
  );
}

/** @param {string} href @returns {Promise<void>} */
function loadStylesheet(href) {
  const existing = /** @type {HTMLLinkElement[]} */ ([
    ...document.querySelectorAll('link[rel="stylesheet"]'),
  ]).find((link) => link.href === new URL(href, document.baseURI).href);
  if (existing?.sheet !== null && existing?.sheet !== undefined)
    return Promise.resolve();
  const cached = stylesheetLoads.get(href);
  if (cached !== undefined) return cached;
  const link = existing ?? document.createElement("link");
  const created = existing === undefined;
  if (created) {
    link.rel = "stylesheet";
    link.href = href;
  }
  /** @type {Promise<void>} */
  const load = new Promise((resolve, reject) => {
    link.addEventListener("load", () => resolve(), { once: true });
    link.addEventListener(
      "error",
      () => reject(new Error(`Myrid could not load stylesheet '${href}'.`)),
      { once: true },
    );
  });
  /** @type {Promise<void>} */
  let tracked;
  tracked = load.catch((error) => {
    if (stylesheetLoads.get(href) === tracked) stylesheetLoads.delete(href);
    if (created) link.remove();
    throw error;
  });
  stylesheetLoads.set(href, tracked);
  if (created) document.head.append(link);
  return tracked;
}
