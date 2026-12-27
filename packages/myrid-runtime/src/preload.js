// @ts-check

/** @typedef {"adaptive" | "eager" | "progressive"} DeliveryMode */
/** @typedef {{effectiveType?: string, rtt?: number, downlink?: number, saveData?: boolean}} NetworkInformation */

/** @type {Set<string>} */
const preloadedResources = new Set();

/**
 * @param {DeliveryMode} mode
 * @param {{online?: boolean, connection?: NetworkInformation}} [environment]
 */
export function shouldPreloadModules(mode, environment) {
  if (mode === "eager") return true;
  if (mode === "progressive") return false;
  const browserNavigator =
    /** @type {Navigator & {connection?: NetworkInformation}} */ (
      typeof navigator === "undefined" ? {} : navigator
    );
  const online = environment?.online ?? browserNavigator.onLine;
  const connection = environment?.connection ?? browserNavigator.connection;
  if (
    online === false ||
    connection?.saveData === true ||
    connection === undefined
  )
    return false;
  if (
    connection.effectiveType === "slow-2g" ||
    connection.effectiveType === "2g"
  )
    return false;
  if ((connection.rtt ?? 0) > 500 || (connection.downlink ?? 10) < 1.5)
    return false;
  return true;
}

/**
 * Schedule native browser preloads without evaluating application modules.
 * @param {readonly string[]} modules
 * @param {readonly string[]} stylesheets
 * @param {DeliveryMode} [mode]
 * @param {{online?: boolean, connection?: NetworkInformation}} [environment]
 */
export function scheduleModulePreloads(
  modules,
  stylesheets,
  mode = "adaptive",
  environment,
) {
  if (
    typeof document === "undefined" ||
    !shouldPreloadModules(mode, environment)
  )
    return;
  const schedule = () => {
    for (const [href, relation] of [
      ...modules.map((href) => [href, "modulepreload"]),
      ...stylesheets.map((href) => [href, "style"]),
    ]) {
      if (preloadedResources.has(href)) continue;
      preloadedResources.add(href);
      const link = document.createElement("link");
      link.rel = relation === "style" ? "preload" : "modulepreload";
      if (relation === "style") link.as = "style";
      link.href = href;
      document.head.append(link);
    }
  };
  if (typeof requestIdleCallback === "function")
    requestIdleCallback(schedule, { timeout: 2000 });
  else setTimeout(schedule, 0);
}
