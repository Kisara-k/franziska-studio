// The main workspace: being with and talking to the character, and the extensions as they
// are delivered. It owns its own navigation.
import {
  Activity,
  BarChart3,
  BookHeart,
  Brain,
  CalendarDays,
  ListTodo,
  MessagesSquare,
  Repeat,
  Settings,
  Sparkles,
  Sun,
  Target,
  Zap,
  type LucideIcon,
} from "lucide-react";
import { useEffect, useState, type ComponentType } from "react";
import { nav } from "../app/nav";
import { errorText } from "../core/api";
import { destinationVisible, landingDestination, moduleFor, setModule, useModules } from "../core/modules";
import { Empty, Notice, useIconsOnly } from "../design/ui";
import { AutomationsPage } from "./Automations";
import { CharacterHome } from "./CharacterHome";
import { Conversations } from "./Conversations";
import { MemoryPage } from "./Memory";
import { ActivityPage, GoalsPage, HabitsPage, ReflectionPage, ReviewsPage } from "./Personal";
import { PlannerPage, TodayPage } from "./Planner";
import { TasksPage } from "./Tasks";

interface Destination {
  id: string;
  label: string;
  icon: LucideIcon;
  group: string;
  component: ComponentType;
}

export const destinations: Destination[] = [
  { id: "P02", label: "Character", icon: Sparkles, group: "Character", component: CharacterHome },
  { id: "P03", label: "Conversations", icon: MessagesSquare, group: "Character", component: Conversations },
  { id: "P11", label: "Personal Memory", icon: Brain, group: "Character", component: MemoryPage },
  { id: "P01", label: "Today", icon: Sun, group: "Day", component: TodayPage },
  { id: "P04", label: "Planner", icon: CalendarDays, group: "Day", component: PlannerPage },
  { id: "P05", label: "Tasks", icon: ListTodo, group: "Day", component: TasksPage },
  { id: "P06", label: "Habits", icon: Repeat, group: "Personal", component: HabitsPage },
  { id: "P07", label: "Reflection", icon: BookHeart, group: "Personal", component: ReflectionPage },
  { id: "P08", label: "Goals", icon: Target, group: "Personal", component: GoalsPage },
  { id: "P09", label: "Reviews", icon: BarChart3, group: "Personal", component: ReviewsPage },
  { id: "P10", label: "Activity History", icon: Activity, group: "Personal", component: ActivityPage },
  { id: "P12", label: "Automations", icon: Zap, group: "Day", component: AutomationsPage },
];

export function destinationLabel(id: string): string {
  return destinations.find((d) => d.id === id)?.label ?? "";
}

/** Shown in place of a destination whose module is off, for a link that still leads there. */
function ModuleOff({ destination }: { destination: Destination }) {
  const { list } = useModules();
  const [error, setError] = useState<string | null>(null);
  const key = moduleFor(destination.id) ?? "";
  const name = list.find((m) => m.key === key)?.name ?? destination.label;
  return (
    <div className="page">
      <div className="page-inner">
        <Empty icon={<destination.icon aria-hidden />} title={`${destination.label} is turned off`}>
          It belongs to {name}, which is off. Your records are kept.
          <div className="row" style={{ justifyContent: "center", marginTop: 12 }}>
            <button
              className="btn primary"
              onClick={() => setModule(key, true).catch((e) => setError(errorText(e)))}
            >
              Turn on {name}
            </button>
            <button className="btn" onClick={() => nav.openConfig("C09")}>
              Open Modules
            </button>
          </div>
        </Empty>
        {error && <Notice tone="danger">{error}</Notice>}
      </div>
    </div>
  );
}

export function MainWorkspace(props: { hidden: boolean; destination: string }) {
  const iconsOnly = useIconsOnly();
  const { enabled, loaded } = useModules();
  const shown = destinations.filter((d) => destinationVisible(d.id, enabled));
  const current = destinations.find((d) => d.id === props.destination) ?? destinations[0];
  const currentOff = !destinationVisible(current.id, enabled);
  const groups = ["Day", "Character", "Personal"].filter((g) => shown.some((d) => d.group === g));
  // When a switch hides the destination in view, move to the character. A later link to a
  // hidden destination is left alone and shows how to turn it back on.
  const switches = JSON.stringify(enabled);
  useEffect(() => {
    if (!loaded) return;
    const here = nav.get().destination;
    const landing = landingDestination(here, JSON.parse(switches));
    if (landing !== here) nav.openMain(landing);
  }, [loaded, switches]);
  return (
    <div className="workspace" hidden={props.hidden}>
      <nav className="sidenav glide" aria-label="Main workspace">
        {groups.map((group) => (
          <div key={group} style={{ display: "contents" }}>
            {groups.length > 1 && <div className="group-label">{group}</div>}
            {shown
              .filter((d) => d.group === group)
              .map((d) => (
                <button
                  key={d.id}
                  className="navitem"
                  aria-current={d.id === current.id ? "page" : undefined}
                  aria-label={d.label}
                  title={iconsOnly ? d.label : undefined}
                  onClick={() => nav.openMain(d.id)}
                >
                  <d.icon aria-hidden />
                  <span className="navlabel">{d.label}</span>
                </button>
              ))}
          </div>
        ))}
        <div className="spacer" />
        <button
          className="navitem studio"
          onClick={() => nav.openConfig()}
          aria-label="Franziska Studio"
          title={iconsOnly ? "Franziska Studio (Ctrl+,)" : "Ctrl+,"}
        >
          <Settings aria-hidden />
          <span className="navlabel">Studio</span>
        </button>
      </nav>
      <div className="pane">
        {currentOff && <ModuleOff destination={current} />}
        {/* Every shown destination stays mounted so its scroll position and inputs survive. */}
        {shown.map((d) => (
          <div
            key={d.id}
            hidden={d.id !== current.id}
            style={{
              display: d.id === current.id ? "flex" : "none",
              flex: 1,
              minHeight: 0,
              flexDirection: "column",
            }}
          >
            <d.component />
          </div>
        ))}
      </div>
    </div>
  );
}
