import { navItems, type Section } from "./Sidebar";

interface HeaderProps {
  activeSection: Section;
}

export function Header({ activeSection }: HeaderProps) {
  const current = navItems.find((item) => item.id === activeSection);

  return (
    <header className="h-12 shrink-0 border-b border-border bg-background flex items-center px-4">
      {current && (
        <div className="flex items-center gap-2">
          <current.icon className="size-4 text-muted-foreground" />
          <span className="text-sm font-medium">{current.label}</span>
        </div>
      )}
    </header>
  );
}
