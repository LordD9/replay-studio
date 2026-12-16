import { Link, Navigate, Route, Routes, useLocation } from "react-router";
import { isDesktop, useDesktopState } from "./desktop/api";
import { SettingsPage } from "./desktop/SettingsPage";
import { SetupPage } from "./desktop/SetupPage";
import { MatchListPage } from "./pages/MatchListPage";
import { MatchPage } from "./pages/MatchPage";

const studioRoutes = [
  <Route key="list" path="/" element={<MatchListPage />} />,
  <Route key="match" path="/matches/:game/:id" element={<MatchPage />} />,
  <Route
    key="missing"
    path="*"
    element={
      <p>
        Page not found. <Link to="/">All matches</Link>
      </p>
    }
  />,
];

/** The Windows app adds its setup and settings, and sends a first run to the setup. */
function DesktopRoutes() {
  const state = useDesktopState(true);
  const location = useLocation();
  if (state.isPending) {
    return <p className="muted">Loading</p>;
  }
  if (state.isError) {
    return (
      <p role="alert" className="error">
        {state.error.message}
      </p>
    );
  }
  if (state.data.settings === null && location.pathname !== "/setup") {
    return <Navigate to="/setup" replace />;
  }
  return (
    <Routes>
      <Route path="/setup" element={<SetupPage state={state.data} />} />
      <Route path="/settings" element={<SettingsPage state={state.data} />} />
      {studioRoutes}
    </Routes>
  );
}

export function App() {
  const desktop = isDesktop();
  return (
    <>
      <nav className="topbar">
        <Link to="/" className="brand">
          Replay Studio
        </Link>
        {desktop && (
          <Link to="/settings" className="nav-link">
            Settings
          </Link>
        )}
      </nav>
      <main>{desktop ? <DesktopRoutes /> : <Routes>{studioRoutes}</Routes>}</main>
    </>
  );
}
