import {
  Banknote,
  ArrowLeftRight,
  Settings,
  PanelLeftClose,
  PanelLeftOpen,
  type LucideIcon,
} from "lucide-react";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip";

export type Section = "fiat-ramp" | "settings";

function FiatRampIcon({ className }: { className?: string }) {
  return (
    <span className={`relative inline-flex shrink-0 ${className ?? ""}`}>
      <Banknote className="size-4" />
      <ArrowLeftRight className="size-2 absolute -top-0.5 -right-1.5" />
    </span>
  );
}

export const navItems: { id: Section; icon: LucideIcon | typeof FiatRampIcon; label: string }[] = [
  { id: "fiat-ramp", icon: FiatRampIcon, label: "Fiat On/Off Ramp" },
  { id: "settings", icon: Settings, label: "Settings" },
];

interface SidebarProps {
  collapsed: boolean;
  onToggle: () => void;
  activeSection: Section;
  onSelectSection: (section: Section) => void;
}

export function Sidebar({ collapsed, onToggle, activeSection, onSelectSection }: SidebarProps) {
  return (
    <aside
      className={`h-full bg-sidebar text-sidebar-foreground border-r border-sidebar-border shrink-0 transition-[width] duration-200 overflow-hidden flex flex-col ${collapsed ? "w-14" : "w-60"}`}
    >
      <button
        onDoubleClick={onToggle}
        className="h-12 shrink-0 flex items-center px-4 border-b border-sidebar-border overflow-hidden whitespace-nowrap hover:bg-sidebar-accent transition-colors cursor-pointer w-full text-left"
      >
        <span className="text-sm font-semibold">
          {collapsed ? "CS" : "CryptoSync"}
        </span>
      </button>

      <nav className="flex-1 py-2 flex flex-col gap-1 px-2">
        {navItems.map((item) => {
          const btn = (
            <button
              key={item.id}
              onClick={() => onSelectSection(item.id)}
              className={`flex items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors overflow-hidden whitespace-nowrap w-full ${
                activeSection === item.id
                  ? "bg-sidebar-accent text-sidebar-accent-foreground"
                  : "hover:bg-sidebar-accent hover:text-sidebar-accent-foreground"
              }`}
            >
              <item.icon className="size-4 shrink-0" />
              {!collapsed && <span>{item.label}</span>}
            </button>
          );

          if (collapsed) {
            return (
              <Tooltip key={item.id}>
                <TooltipTrigger asChild>{btn}</TooltipTrigger>
                <TooltipContent side="right">{item.label}</TooltipContent>
              </Tooltip>
            );
          }

          return btn;
        })}
      </nav>

      <div className="shrink-0 border-t border-sidebar-border py-2 px-2">
        {collapsed ? (
          <Tooltip>
            <TooltipTrigger asChild>
              <button
                onClick={onToggle}
                className="flex items-center gap-3 rounded-md px-3 py-2 text-sm w-full hover:bg-sidebar-accent hover:text-sidebar-accent-foreground transition-colors overflow-hidden whitespace-nowrap text-muted-foreground"
              >
                <PanelLeftOpen className="size-4 shrink-0" />
              </button>
            </TooltipTrigger>
            <TooltipContent side="right">Expand</TooltipContent>
          </Tooltip>
        ) : (
          <button
            onClick={onToggle}
            className="flex items-center gap-3 rounded-md px-3 py-2 text-sm w-full hover:bg-sidebar-accent hover:text-sidebar-accent-foreground transition-colors overflow-hidden whitespace-nowrap text-muted-foreground"
          >
            <PanelLeftClose className="size-4 shrink-0" />
            <span>Collapse</span>
          </button>
        )}
      </div>
    </aside>
  );
}
