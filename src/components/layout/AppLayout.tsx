import { useState, type ReactNode } from "react";
import { Sidebar, type Section } from "./Sidebar";
import { Header } from "./Header";
import { Footer } from "./Footer";

interface AppLayoutProps {
  activeSection: Section;
  onSelectSection: (section: Section) => void;
  children: ReactNode;
}

export function AppLayout({ activeSection, onSelectSection, children }: AppLayoutProps) {
  const [sidebarOpen, setSidebarOpen] = useState(true);

  return (
    <div className="h-full w-full flex">
      <Sidebar
        collapsed={!sidebarOpen}
        onToggle={() => setSidebarOpen(!sidebarOpen)}
        activeSection={activeSection}
        onSelectSection={onSelectSection}
      />

      <div className="flex flex-col flex-1 min-w-0">
        <Header activeSection={activeSection} />

        <main className="flex-1 overflow-auto bg-background p-4">
          {children}
        </main>

        <Footer />
      </div>
    </div>
  );
}
