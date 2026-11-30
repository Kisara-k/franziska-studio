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
  type LucideIcon,
} from "lucide-react";
import type { ComponentType } from "react";
import { nav } from "../app/nav";
import { CharacterHome } from "./CharacterHome";
import { Conversations } from "./Conversations";
import { MemoryPage } from "./Memory";
import { ActivityPage, GoalsPage, HabitsPage, JournalWellbeingPage, ReviewsPage } from "./Personal";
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
  { id: "P05", label: "Tasks & Projects", icon: ListTodo, group: "Day", component: TasksPage },
  { id: "P06", label: "Habits & Routines", icon: Repeat, group: "Personal", component: HabitsPage },
  {
    id: "P07",
    label: "Journal & Wellbeing",
    icon: BookHeart,
    group: "Personal",
    component: JournalWellbeingPage,
  },
  { id: "P08", label: "Goals & Aspirations", icon: Target, group: "Personal", component: GoalsPage },
  { id: "P09", label: "Reviews & Insights", icon: BarChart3, group: "Personal", component: ReviewsPage },
  { id: "P10", label: "Activity History", icon: Activity, group: "Personal", component: ActivityPage },
];

export function destinationLabel(id: string): string {
  return destinations.find((d) => d.id === id)?.label ?? "";
}

export function MainWorkspace(props: { hidden: boolean; destination: string }) {
  const current = destinations.find((d) => d.id === props.destination) ?? destinations[0];
  const groups = ["Day", "Character", "Personal"].filter((g) => destinations.some((d) => d.group === g));
  return (
    <div className="workspace" hidden={props.hidden}>
      <nav className="sidenav" aria-label="Main workspace">
        {groups.map((group) => (
          <div key={group} style={{ display: "contents" }}>
            {groups.length > 1 && <div className="group-label">{group}</div>}
            {destinations
              .filter((d) => d.group === group)
              .map((d) => (
                <button
                  key={d.id}
                  className="navitem"
                  aria-current={d.id === current.id ? "page" : undefined}
                  aria-label={d.label}
                  title={d.label}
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
          className="navitem switch"
          onClick={() => nav.openConfig()}
          aria-label="Configuration"
          title="Configuration (Ctrl+,)"
        >
          <Settings aria-hidden />
          <span className="navlabel">Configuration</span>
        </button>
      </nav>
      <div className="pane">
        {/* Every destination stays mounted so its scroll position and inputs survive. */}
        {destinations.map((d) => (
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
