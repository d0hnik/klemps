import { Navigate, Route, Routes } from "react-router-dom";
import { MainMenuView } from "../views/MainMenu";
import { GameSetupView } from "../views/GameSetup";
import { GameView } from "../views/GamePage";
import { Footer } from "./AppLayout/Footer";
import { Header } from "./AppLayout/Header";
import { useAuth } from "../auth/useAuth";

export function App() {
  const { user, isLoading, error, retry } = useAuth();

  if (isLoading) {
    return <div>Loading...</div>;
  }

  if (error || !user) {
    return (
      <div>
        <p>{error ?? "User unavailable"}</p>
        <button onClick={retry}>Retry</button>
      </div>
    );
  }

  return (
    <div className="flex min-h-screen flex-col">
      <Header />
      <main className="flex-1">
        <Routes>
          <Route path="/" element={<MainMenuView />} />
          <Route path="/setup" element={<GameSetupView />} />
          <Route path="/game" element={<GameView />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </main>

      <Footer />
    </div>
  );
}
