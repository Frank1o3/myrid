import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import styles from "./route-07.module.css";

export function Route07() {
  return <section id="benchmark-route-07" className={styles.page}><h2>Route 07</h2><p>{getRouteDescription(7)}</p><RoutePanel /></section>;
}
