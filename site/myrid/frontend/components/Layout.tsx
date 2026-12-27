import { Link } from "@myrid/router";
import { router, path } from "../router";
import s from "./Layout.module.css";

function NavLink(props: { to: string; label: string }) {
  return (
    <span className={path.get() === props.to ? s.active : ""}>
      <Link router={router} to={props.to}>{props.label}</Link>
    </span>
  );
}

export function Header() {
  return (
    <header className={s.header}>
      <div className={`wrap ${s.bar}`}>
        <Link router={router} to="/" className={s.brand}>myrid.</Link>
        <nav className={s.nav} aria-label="Main">
          <NavLink to="/" label="Home" />
          <NavLink to="/start" label="Get started" />
          <NavLink to="/faq" label="FAQ" />
          <NavLink to="/roadmap" label="Roadmap" />
          <a href="https://github.com/Frank1o3/myrid">GitHub ↗</a>
        </nav>
      </div>
    </header>
  );
}

export function Footer() {
  return (
    <footer className={`wrap ${s.footer}`}>
      <p>BSD-3-Clause. Experimental, pre-alpha software.</p>
      <p>Built with substantial AI assistance. The maintainer sets direction and reviews changes.</p>
    </footer>
  );
}
