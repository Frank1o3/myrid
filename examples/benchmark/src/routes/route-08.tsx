import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import { copy } from "./route-08-copy";
import styles from "./route-08.module.css";

export function Route08() {
  return <section id="benchmark-route-08" className={styles.page}><h2>Route 08</h2><p>{getRouteDescription(8)}</p><p>{copy}</p><RoutePanel /></section>;
}
