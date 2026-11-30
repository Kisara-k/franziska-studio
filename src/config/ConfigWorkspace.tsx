// The configuration workspace. Self-contained: its only inputs are the section to show and
// callbacks; it depends on the shared design system and the core, never on main/.
import {
  ArrowLeft,
  Bell,
  Blocks,
  Bot,
  Database,
  Keyboard,
  LayoutGrid,
  Mic,
  Palette,
  ShieldCheck,
  SlidersHorizontal,
  Stethoscope,
  Wrench,
  type LucideIcon,
} from "lucide-react";
import { type ComponentType, createContext, useContext, useEffect, useRef } from "react";
import { CharacterSetup, Personality, Providers } from "./CharacterSections";
import { DataBackups, Diagnostics, General } from "./CoreSections";
import { Empty } from "../design/ui";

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
  { id: "C02", label: "Character Setup", icon: Palette, group: "Character", component: CharacterSetup },
  {
    id: "C03",
    label: "Personality & Behaviour",
    icon: SlidersHorizontal,
    group: "Character",
    component: Personality,
  },
  {
    id: "C04",
    label: "Voice",
    icon: Mic,
    group: "Character",
    planned: "Speech input and output arrive with the voice milestone.",
  },
  { id: "C05", label: "AI Providers", icon: Bot, group: "Character", component: Providers },
  {
    id: "C06",
    label: "Notifications & Interruptions",
    icon: Bell,
    group: "Utilities",
    planned: "Arrives with reminders and the focus timer.",
  },
  {
    id: "C07",
    label: "Shortcuts & Wheel",
    icon: Keyboard,
    group: "Utilities",
    planned: "Arrives with shortcuts and quick interaction.",
  },
  {
    id: "C08",
    label: "Widgets",
    icon: LayoutGrid,
    group: "Utilities",
    planned: "Arrives with the desktop widgets.",
  },
  {
    id: "C09",
    label: "Modules & Tools",
    icon: Blocks,
    group: "System",
    planned: "Arrives with the first capability modules.",
  },
  {
    id: "C10",
    label: "Permissions & Context",
    icon: ShieldCheck,
    group: "System",
    planned: "Arrives with the first actions the character can take.",
  },
  { id: "C11", label: "Data & Backups", icon: Database, group: "System", component: DataBackups },
  { id: "C12", label: "Diagnostics", icon: Stethoscope, group: "System", component: Diagnostics },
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
  hidden: boolean;
  section: string;
  anchor: string | null;
  onSection: (section: string) => void;
  onReturn: () => void;
  onOpenMain: (destination: string, item?: string) => void;
}) {
  const current = sections.find((s) => s.id === props.section) ?? sections[0];
  const groups = [...new Set(sections.map((s) => s.group))];
  const pane = useRef<HTMLDivElement>(null);

  // A link that names a setting brings it into view and marks it briefly.
  useEffect(() => {
    if (props.hidden || !props.anchor) return;
    const el = pane.current?.querySelector<HTMLElement>(`#${CSS.escape(props.anchor)}`);
    if (!el) return;
    el.scrollIntoView({ block: "center" });
    const target = el.closest(".section") ?? el;
    target.classList.remove("flash");
    void (target as HTMLElement).offsetWidth;
    target.classList.add("flash");
  }, [props.anchor, props.section, props.hidden]);

  return (
    <div className="workspace" hidden={props.hidden}>
      <nav className="sidenav" aria-label="Configuration">
        <button
          className="navitem switch"
          onClick={props.onReturn}
          aria-label="Back to the main workspace"
          title="Back (Ctrl+,)"
        >
          <ArrowLeft aria-hidden />
          <span className="navlabel">Back</span>
        </button>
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
                  title={s.label}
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
