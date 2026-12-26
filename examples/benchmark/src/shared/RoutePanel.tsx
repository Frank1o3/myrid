import styles from "./RoutePanel.module.css";

export function RoutePanel() {
  return (
    <aside className={styles.panel}>
      <strong>Shared route panel</strong>
      <span>Loaded through a common route dependency.</span>
    </aside>
  );
}
