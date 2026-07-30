import { Aperture, Film, MessageSquare, Settings, TvMinimalPlay, Cpu, Hand } from "lucide-react";
import { useAppStore } from "../../store/useAppStore";

const tabs = [
  { label: "Dashboard", value: "dash", icon: Cpu },
  { label: "MPV", value: "mpv", icon: TvMinimalPlay },
  { label: "OBS", value: "obs", icon: Aperture },
  { label: "Chat", value: "chat", icon: MessageSquare },
  { label: "Media", value: "media", icon: Film },
  { label: "Settings", value: "settings", icon: Settings }
];

export function Sidebar() {
  const { activeTab, setTab, appMode, setAppMode } = useAppStore();

  return (
    <div className="h-full w-64 bg-zinc-950 border-r border-zinc-800 flex flex-col text-zinc-300 select-none">
      <div className="flex items-center h-16 px-6 border-b border-zinc-800">
        <h1 className="text-xl font-semibold tracking-wide text-zinc-100">Roboductor</h1>
      </div>

      <div className="flex-1 py-6 flex flex-col gap-1 px-3 overflow-y-auto">
        <div className="text-xs font-semibold text-zinc-500 uppercase tracking-wider mb-2 px-3">
          Panels
        </div>
        {tabs.map(({ label, value, icon: Icon }) => {
          const isActive = activeTab === value;
          return (
            <button
              key={value}
              onClick={() => setTab(value)}
              className={`w-full flex items-center gap-3 px-3 py-2 rounded-md transition-colors ${isActive
                ? "bg-zinc-800 text-zinc-100 font-medium shadow-sm"
                : "hover:bg-zinc-800/50 hover:text-zinc-100"
                }`}
            >
              <Icon size={18} className={isActive ? "text-zinc-100" : "text-zinc-400"} />
              <span>{label}</span>
            </button>
          );
        })}
      </div>

      <div className="p-4 border-t border-zinc-800 bg-zinc-900/30">
        <div className="text-xs font-semibold text-zinc-500 uppercase tracking-wider mb-3">
          Conducting Mode
        </div>
        <div className="flex bg-zinc-950 rounded-lg p-1 border border-zinc-800">
          <button
            onClick={() => setAppMode("Automatic")}
            className={`flex-1 flex items-center justify-center gap-2 py-1.5 text-sm font-medium rounded-md transition-all ${appMode === "Automatic" ? "bg-zinc-800 text-zinc-100 shadow" : "text-zinc-500 hover:text-zinc-300"
              }`}
          >
            <Cpu size={14} />
            Auto
          </button>
          <button
            onClick={() => setAppMode("Manual")}
            className={`flex-1 flex items-center justify-center gap-2 py-1.5 text-sm font-medium rounded-md transition-all ${appMode === "Manual" ? "bg-zinc-800 text-zinc-100 shadow" : "text-zinc-500 hover:text-zinc-300"
              }`}
          >
            <Hand size={14} />
            Manual
          </button>
        </div>
      </div>
    </div>
  );
}
