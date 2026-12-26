import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import styles from "./route-06.module.css";

export function Route06() {
  return <section id="benchmark-route-06" className={styles.page}><h2>Route 06</h2><p>{getRouteDescription(6)}</p><RoutePanel /></section>;
}
