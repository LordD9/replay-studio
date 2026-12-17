import { Link, NavLink, Navigate, Route, Routes, useLocation } from "react-router";
import { LanguageSelect } from "./components/LanguageSelect";
import { QueryView } from "./components/QueryView";
import { isDesktop, useDesktopState } from "./desktop/api";
import { SettingsPage } from "./desktop/SettingsPage";
import { SetupPage } from "./desktop/SetupPage";
import { LocaleProvider, useI18n } from "./i18n";
import { MatchListPage } from "./pages/MatchListPage";
import { MatchPage } from "./pages/MatchPage";
import { ButtonLink, Card, EmptyState, Loading, Skeleton, ToastProvider } from "./primitives";

function NotFound() {
  const { m } = useI18n();
  return (
    <EmptyState
      icon="compass"
      title={m.notFound.title}
      action={<ButtonLink to="/">{m.notFound.action}</ButtonLink>}
    >
      <p>{m.notFound.body}</p>
    </EmptyState>
  );
}

const studioRoutes = [
  <Route key="list" path="/" element={<MatchListPage />} />,
  <Route key="match" path="/matches/:game/:id" element={<MatchPage />} />,
  <Route key="missing" path="*" element={<NotFound />} />,
];

function DesktopLoading() {
  return (
    <Loading className="page-form">
      <Skeleton shape="title" width={50} />
      <Card>
        <Skeleton shape="line" width={40} />
        <Skeleton shape="block" />
      </Card>
    </Loading>
  );
}

/** The Windows app adds its setup and settings, and sends a first run to the setup. */
function DesktopRoutes() {
  const state = useDesktopState(true);
  const location = useLocation();
  return (
    <QueryView query={state} loading={<DesktopLoading />}>
      {(data) =>
        data.settings === null && location.pathname !== "/setup" ? (
          <Navigate to="/setup" replace />
        ) : (
          <Routes>
            <Route path="/setup" element={<SetupPage state={data} />} />
            <Route path="/settings" element={<SettingsPage state={data} />} />
            {studioRoutes}
          </Routes>
        )
      }
    </QueryView>
  );
}

function Shell() {
  const { m } = useI18n();
  const { pathname } = useLocation();
  const desktop = isDesktop();
  return (
    <>
      <header className="topbar">
        <Link to="/" className="brand">
          <span className="brand-mark" aria-hidden="true" />
          {m.app.name}
        </Link>
        <nav className="topbar-nav" aria-label={m.app.nav}>
          <NavLink
            to="/"
            className={({ isActive }) =>
              isActive || pathname.startsWith("/matches/") ? "nav-link active" : "nav-link"
            }
            end
          >
            {m.app.matches}
          </NavLink>
          {desktop && (
            <NavLink to="/settings" className="nav-link">
              {m.app.settings}
            </NavLink>
          )}
        </nav>
        <div className="topbar-end">
          <LanguageSelect compact />
        </div>
      </header>
      <main className="page">{desktop ? <DesktopRoutes /> : <Routes>{studioRoutes}</Routes>}</main>
    </>
  );
}

export function App() {
  return (
    <LocaleProvider>
      <ToastProvider>
        <Shell />
      </ToastProvider>
    </LocaleProvider>
  );
}
