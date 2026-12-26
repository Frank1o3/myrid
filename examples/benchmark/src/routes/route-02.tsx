import { getRouteDescription } from "../shared/route-data";
import { RoutePanel } from "../shared/RoutePanel";
import { copy } from "./route-02-copy";
import styles from "./route-02.module.css";

export function Route02() {
  return <section id="benchmark-route-02" className={styles.page}><h2>Route 02</h2><p>{getRouteDescription(2)}</p><p>{copy}</p><RoutePanel /></section>;
}
