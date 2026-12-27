import "./styles/site.css";
import { SiteHeader, SiteFooter } from "./components/SiteChrome";
import { HeroSection } from "./sections/HeroSection";
import {
  WhySection,
  ArchitectureSection,
  PackagesSection,
  StatusSection,
  GettingStartedSection,
} from "./sections/InfoSections";

export function App() {
  return (
    <div className="site-shell">
      <a className="skip-link" href="#main-content">Skip to content</a>
      <SiteHeader />
      <main id="main-content">
        <HeroSection />
        <WhySection />
        <ArchitectureSection />
        <PackagesSection />
        <StatusSection />
        <GettingStartedSection />
      </main>
      <SiteFooter />
    </div>
  );
}
