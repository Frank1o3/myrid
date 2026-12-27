import "@myrid/ui/styles.css";
import "./styles/global.css";
import { RouterView } from "@myrid/router";
import { router } from "./router";
import { Header, Footer } from "./components/Layout";

export function App() {
  return (
    <div>
      <Header />
      <main className="wrap"><RouterView router={router} /></main>
      <Footer />
    </div>
  );
}
