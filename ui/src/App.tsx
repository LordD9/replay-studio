import { useEffect } from "react";
import { Link, NavLink, Navigate, Route, Routes, useLocation, useSearchParams } from "react-router";
import { shareLanguage } from "./api/client";
import type { AuthState } from "./api/generated/AuthState";
import { useAuthState } from "./api/queries";
import { AccountMenu } from "./auth/AccountMenu";
import { DevicesPage } from "./auth/DevicesPage";
import { LoginPage } from "./auth/LoginPage";
import { PasswordPage } from "./auth/PasswordPage";
import { loginPath, safeNext } from "./auth/rules";
import { SetupAccountPage } from "./auth/SetupAccountPage";
import { LanguageSelect } from "./components/LanguageSelect";
import { QueryView } from "./components/QueryView";
import { isDesktop, shareTrayLanguage, useDesktopState } from "./desktop/api";
import { SettingsPage } from "./desktop/SettingsPage";
import { SetupPage } from "./desktop/SetupPage";
import { UploadsPage } from "./desktop/UploadsPage";
import { LocaleProvider, useI18n } from "./i18n";
import { MatchListPage } from "./pages/MatchListPage";
import { MatchPage } from "./pages/MatchPage";
import { MediaPage } from "./pages/MediaPage";
import { ButtonLink, Card, EmptyState, Loading, Skeleton, ToastProvider } from "./primitives";

function NotFound() {
  const { m } = useI18n();
  return (
    <EmptyState
      icon="compass"
      headingLevel={1}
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
  <Route key="media" path="/media" element={<MediaPage />} />,
  <Route key="storage" path="/storage" element={<Navigate to="/media?tab=storage" replace />} />,
  <Route key="password" path="/account/password" element={<PasswordPage />} />,
  <Route key="devices" path="/account/devices" element={<DevicesPage />} />,
  <Route key="missing" path="*" element={<NotFound />} />,
];

function FormLoading() {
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
    <QueryView query={state} loading={<FormLoading />}>
      {(data) =>
        data.settings === null && location.pathname !== "/setup" ? (
          <Navigate to="/setup" replace />
        ) : (
          <Routes>
            <Route path="/setup" element={<SetupPage state={data} />} />
            <Route path="/settings" element={<SettingsPage state={data} />} />
            <Route path="/uploads" element={<UploadsPage />} />
            {studioRoutes}
          </Routes>
        )
      }
    </QueryView>
  );
}

/**
 * A browser logs in before anything else. A server with no account yet may also be an all-in-one
 * PC that set no token and asks for nothing, so `setup_required` leads to the setup only once a
 * call is refused (see `QueryView`).
 */
function BrowserRoutes({ auth }: { auth: AuthState }) {
  const location = useLocation();
  const [search] = useSearchParams();
  const at = location.pathname;
  if (auth.state === "logged_in" && (at === "/login" || at === "/setup")) {
    return <Navigate to={safeNext(search.get("next"))} replace />;
  }
  if (auth.state === "logged_out" && at !== "/login") {
    return <Navigate to={at === "/setup" ? "/login" : loginPath(location)} replace />;
  }
  if (auth.state === "setup_required" && at === "/login") {
    return <Navigate to="/setup" replace />;
  }
  return (
    <Routes>
      <Route path="/login" element={<LoginPage />} />
      <Route path="/setup" element={<SetupAccountPage />} />
      {studioRoutes}
    </Routes>
  );
}

/** Best effort: a server that refuses or does not answer keeps the language it had. */
function useShareLanguage(allowed: boolean) {
  const { locale } = useI18n();
  useEffect(() => {
    if (allowed) {
      shareLanguage(locale).catch(() => undefined);
    }
  }, [allowed, locale]);
}

/** The Windows app's tray writes in the window's language. */
function useShareTrayLanguage(desktop: boolean) {
  const { locale } = useI18n();
  useEffect(() => {
    if (desktop) {
      shareTrayLanguage(locale).catch(() => undefined);
    }
  }, [desktop, locale]);
}

function Shell() {
  const { m } = useI18n();
  const { pathname } = useLocation();
  const desktop = isDesktop();
  const auth = useAuthState();
  const account = auth.data?.state === "logged_in" ? auth.data.account : null;
  const loggedOut = auth.data?.state === "logged_out";
  useShareLanguage(desktop || account !== null);
  useShareTrayLanguage(desktop);
  return (
    <>
      <header className="topbar">
        <Link to="/" className="brand">
          <span className="brand-mark" aria-hidden="true" />
          {m.app.name}
        </Link>
        {!loggedOut && pathname !== "/setup" && pathname !== "/login" && (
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
            <NavLink to="/media" className="nav-link">
              {m.app.media}
            </NavLink>
            {desktop && (
              <NavLink to="/uploads" className="nav-link">
                {m.app.uploads}
              </NavLink>
            )}
            {desktop && (
              <NavLink to="/settings" className="nav-link">
                {m.app.settings}
              </NavLink>
            )}
          </nav>
        )}
        <div className="topbar-end">
          {account === null ? (
            <LanguageSelect place="header" />
          ) : (
            <AccountMenu account={account} canLogOut={!desktop} />
          )}
        </div>
      </header>
      <main className="page">
        {desktop ? (
          <DesktopRoutes />
        ) : (
          <QueryView query={auth} loading={<FormLoading />}>
            {(state) => <BrowserRoutes auth={state} />}
          </QueryView>
        )}
      </main>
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
