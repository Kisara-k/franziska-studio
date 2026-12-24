// C17 Appearance: the shared appearance panel. Every setting applies to all windows at once.
import { AppearanceSettings } from "../theme-kit/ui/AppearanceSettings";

export function AppearanceSection() {
  return (
    <>
      <div className="page-head">
        <div>
          <h1>Appearance</h1>
          <p>How Franziska, Studio and the desktop widgets look.</p>
        </div>
      </div>
      <section className="section">
        <AppearanceSettings />
      </section>
    </>
  );
}
