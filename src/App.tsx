import "./assets/CSS/App.css";
import { styled } from "@mui/material/styles";
import { Box, Drawer } from "@mui/material";
import { useState } from "react";
import { Menu, Download, ArrowLeftFromLine, Play } from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

const sidebarWidth = "15%";

const Main = styled("main", { shouldForwardProp: (prop) => prop !== "open" })<{
  open?: boolean;
}>(({ theme }) => ({
  flexGrow: 1,
  padding: theme.spacing(2),
  transition: theme.transitions.create("margin", {
    easing: theme.transitions.easing.sharp,
    duration: theme.transitions.duration.leavingScreen,
  }),
  marginLeft: `-${sidebarWidth}`,
  variants: [
    {
      props: ({ open }) => open,
      style: {
        transition: theme.transitions.create("margin", {
          easing: theme.transitions.easing.easeOut,
          duration: theme.transitions.duration.enteringScreen,
        }),
        marginLeft: 0,
      },

    },
  ],
}));

async function SpawnMPV() {
  invoke('spawn_mpv')
}

function App() {
  const [open, setOpen] = useState(false);

  const handleSidebar = () => {
    setOpen(!open);
  }

  return (
    <Box className="flex bg-gray-900 text-white w-screen h-screen">
      <Drawer className="" sx={{
        width: sidebarWidth, flexShrink: 0, '& .MuiDrawer-paper': {
          width: sidebarWidth,
          boxSizing: 'border-box',
          backgroundColor: "#1f2937",
          color: "#fff",
        },
      }}
        variant="persistent"
        anchor="left"
        open={open}>
        <div className="w-full h-full pt-3 truncate">
          <div className="flex items-center justify-end h-[5vh]">
            <button onClick={handleSidebar} className="hover:cursor-pointer">
              <ArrowLeftFromLine size="36" />
            </button>
          </div>
          <div className="pt-10">
            <button className="mr-2 ms-2 h-[5vh] w-full flex text-center text-xl items-center hover:cursor-pointer">
              <Download size="30" />
              <span className="w-full mr-3">QBittorrent</span>
            </button>
          </div>
          <div className="pt-10">
            <button className="mr-2 ms-2 h-[5vh] w-full flex text-center text-xl items-center hover:cursor-pointer"
              onClick={SpawnMPV}>
              <Play size="30" />
              <span className="w-full mr-3">MPV</span>
            </button>
          </div>
        </div>
      </Drawer>
      <Main open={open}>
        <div className="h-[10vh]">
          {!open && <button onClick={handleSidebar} className="hover:cursor-pointer">
            <Menu size="36" />
          </button>}
        </div>
      </Main>
    </Box>
  );
}

export default App;
