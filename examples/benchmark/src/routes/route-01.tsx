import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import styles from "./route-01.module.css";

export function Route01() {
  return <section id="benchmark-route-01" className={styles.page}><h2>Route 01</h2><p>{getRouteDescription(1)}</p><RoutePanel /></section>;
}
