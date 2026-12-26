import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import styles from "./route-03.module.css";

export function Route03() {
  return <section id="benchmark-route-03" className={styles.page}><h2>Route 03</h2><p>{getRouteDescription(3)}</p><RoutePanel /></section>;
}
