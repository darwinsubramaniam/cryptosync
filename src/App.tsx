import { useState } from "react";
import { AppLayout } from "@/components/layout/AppLayout";
import type { Section } from "@/components/layout/Sidebar";

function App() {
  const [activeSection, setActiveSection] = useState<Section>("fiat-ramp");

  return (
    <AppLayout activeSection={activeSection} onSelectSection={setActiveSection}>
      <p className="text-muted-foreground">
        {activeSection} content goes here
      </p>
    </AppLayout>
  );
}

export default App;
