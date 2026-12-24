// The configuration workspace. Self-contained: its only inputs are the section to show and
// callbacks; it depends on the shared design system and the core, never on main/.
import {
  AppWindow,
  Bell,
  Blocks,
  Bot,
  Brain,
  Database,
  Eye,
  Keyboard,
  LayoutGrid,
  Mic,
  Palette,
  ShieldCheck,
  SlidersHorizontal,
  Stethoscope,
  SunMoon,
  Wrench,
  type LucideIcon,
} from "lucide-react";
import { type ComponentType, createContext, useContext, useEffect, useRef } from "react";
import { AppearanceSection } from "./AppearanceSection";
import { CharacterSetup, Personality } from "./CharacterSections";
import { Models } from "./ModelsSection";
import { DataBackups, Diagnostics, General } from "./CoreSections";
import { MemorySettings } from "./MemorySettings";
import { Modules, Notifications, Permissions } from "./PolicySections";
import { Shortcuts, Widgets } from "./UtilitySections";
import { Voice } from "./VoiceSection";
import { Applications } from "./AppsSection";
import { Workings } from "./Workings";
import { Empty, useIconsOnly } from "../design/ui";

interface Section {
  id: string;
  label: string;
  icon: LucideIcon;
  group: string;
  component?: ComponentType;
  /** Shown when the section's capability is not delivered yet. */
  planned?: string;
}

export const sections: Section[] = [
  { id: "C01", label: "General", icon: Wrench, group: "Application", component: General },
  { id: "C17", label: "Appearance", icon: SunMoon, group: "Application", component: AppearanceSection },
  { id: "C02", label: "Character Setup", icon: Palette, group: "Character", component: CharacterSetup },
  { id: "C03", label: "Personality", icon: SlidersHorizontal, group: "Character", component: Personality },
  // C13 is reserved; the id says nothing about the order.
  { id: "C14", label: "Memory", icon: Brain, group: "Character", component: MemorySettings },
  { id: "C04", label: "Voice", icon: Mic, group: "Character", component: Voice },
  { id: "C05", label: "Models", icon: Bot, group: "Character", component: Models },
  { id: "C06", label: "Notifications", icon: Bell, group: "Utilities", component: Notifications },
  { id: "C07", label: "Shortcuts", icon: Keyboard, group: "Utilities", component: Shortcuts },
  { id: "C08", label: "Widgets", icon: LayoutGrid, group: "Utilities", component: Widgets },
  { id: "C09", label: "Modules", icon: Blocks, group: "System", component: Modules },
  { id: "C16", label: "Applications", icon: AppWindow, group: "System", component: Applications },
  { id: "C10", label: "Permissions", icon: ShieldCheck, group: "System", component: Permissions },
  { id: "C11", label: "Data", icon: Database, group: "System", component: DataBackups },
  { id: "C12", label: "Diagnostics", icon: Stethoscope, group: "System", component: Diagnostics },
  { id: "C15", label: "Workings", icon: Eye, group: "System", component: Workings },
];

export function sectionLabel(id: string): string {
  return sections.find((s) => s.id === id)?.label ?? "";
}

interface Links {
  openSection: (section: string) => void;
  openMain: (destination: string, item?: string) => void;
  anchor: string | null;
}
const LinksContext = createContext<Links>({ openSection: () => {}, openMain: () => {}, anchor: null });
export const useConfigLinks = () => useContext(LinksContext);

export function ConfigWorkspace(props: {
  section: string;
  anchor: string | null;
  onSection: (section: string) => void;
  onOpenMain: (destination: string, item?: string) => void;
}) {
  const iconsOnly = useIconsOnly();
  const current = sections.find((s) => s.id === props.section) ?? sections[0];
  const groups = [...new Set(sections.map((s) => s.group))];
  const pane = useRef<HTMLDivElement>(null);

  // A link that names a setting brings it into view and marks it briefly.
  useEffect(() => {
    if (!props.anchor) return;
    const el = pane.current?.querySelector<HTMLElement>(`#${CSS.escape(props.anchor)}`);
    if (!el) return;
    el.scrollIntoView({ block: "center" });
    const target = el.closest(".section") ?? el;
    target.classList.remove("flash");
    void (target as HTMLElement).offsetWidth;
    target.classList.add("flash");
  }, [props.anchor, props.section]);

  return (
    <div className="workspace">
      <nav className="sidenav glide" aria-label="Configuration">
        {groups.map((group) => (
          <div key={group} style={{ display: "contents" }}>
            <div className="group-label">{group}</div>
            {sections
              .filter((s) => s.group === group)
              .map((s) => (
                <button
                  key={s.id}
                  className="navitem"
                  aria-current={s.id === current.id ? "page" : undefined}
                  aria-label={s.label}
                  title={iconsOnly ? s.label : undefined}
                  onClick={() => props.onSection(s.id)}
                >
                  <s.icon aria-hidden />
                  <span className="navlabel truncate">{s.label}</span>
                </button>
              ))}
          </div>
        ))}
      </nav>
      <div className="pane" ref={pane}>
        <LinksContext.Provider
          value={{ openSection: props.onSection, openMain: props.onOpenMain, anchor: props.anchor }}
        >
          {/* Sections stay mounted: a change not yet applied is still there on return. */}
          {sections.map((s) => (
            <div key={s.id} className="page" hidden={s.id !== current.id}>
              <div className="page-inner">
                {s.component ? (
                  <s.component />
                ) : (
                  <>
                    <div className="page-head">
                      <h1>{s.label}</h1>
                    </div>
                    <Empty icon={<s.icon aria-hidden />} title="Planned, not available yet">
                      {s.planned}
                    </Empty>
                  </>
                )}
              </div>
            </div>
          ))}
        </LinksContext.Provider>
      </div>
    </div>
  );
}
