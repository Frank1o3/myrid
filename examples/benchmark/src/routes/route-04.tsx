import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import styles from "./route-04.module.css";

export function Route04() {
  return <section id="benchmark-route-04" className={styles.page}><h2>Route 04</h2><p>{getRouteDescription(4)}</p><RoutePanel /></section>;
}
