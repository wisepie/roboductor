import "./App.css";
import { Sidebar } from "./components/sidebar/Sidebar";
import { useAppStore } from "./store/useAppStore";

function App() {
  const activeTab = useAppStore((state) => state.activeTab);

  return (
    <main className="max-h-screen max-w-screen h-screen w-screen bg-zinc-900 text-white flex overflow-hidden">
      <Sidebar />

      <div className="flex-1 flex flex-col overflow-hidden">
        <header className="h-16 border-b border-zinc-800 flex items-center px-8 bg-zinc-950/50">
          <h2 className="text-sm font-medium text-zinc-400 uppercase tracking-widest">
            {activeTab}
          </h2>
        </header>

        <div className="flex-1 p-8 overflow-y-auto">
          <div className="h-full border-2 border-dashed border-zinc-800 rounded-xl flex items-center justify-center text-zinc-600">
            {activeTab} Content Area
          </div>
        </div>
      </div>
    </main>
  );
}

export default App;
