import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import styles from "./route-05.module.css";

export function Route05() {
  return <section id="benchmark-route-05" className={styles.page}><h2>Route 05</h2><p>{getRouteDescription(5)}</p><RoutePanel /></section>;
}
