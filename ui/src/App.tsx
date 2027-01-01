import { useEffect } from "react";
import {
  Link,
  NavLink,
  Navigate,
  Route,
  Routes,
  matchPath,
  useLocation,
  useSearchParams,
} from "react-router";
import { shareLanguage } from "./api/client";
import type { AuthState } from "./api/generated/AuthState";
import { useAccent, useAuthState, useTheme } from "./api/queries";
import { AccountMenu } from "./auth/AccountMenu";
import { DevicesPage } from "./auth/DevicesPage";
import { GamesPage } from "./auth/GamesPage";
import { LoginPage } from "./auth/LoginPage";
import { PasswordPage } from "./auth/PasswordPage";
import { loginPath, safeNext } from "./auth/rules";
import { SetupAccountPage } from "./auth/SetupAccountPage";
import { GameSwitcher } from "./components/GameSwitcher";
import { LanguageSelect } from "./components/LanguageSelect";
import { useCurrentGame } from "./currentGame";
import { QueryView } from "./components/QueryView";
import { isDesktop, shareTrayLanguage, useDesktopState } from "./desktop/api";
import { SettingsPage } from "./desktop/SettingsPage";
import { SetupPage } from "./desktop/SetupPage";
import { UploadsPage } from "./desktop/UploadsPage";
import { LocaleProvider, useI18n } from "./i18n";
import { MatchListPage } from "./pages/MatchListPage";
import { MatchPage } from "./pages/MatchPage";
import { McpPage } from "./pages/McpPage";
import { MediaPage } from "./pages/MediaPage";
import { ButtonLink, Card, EmptyState, Loading, Skeleton, ToastProvider } from "./primitives";
import { listLink } from "./listing";
import { paths } from "./paths";
import { THEMES } from "./themes";

function NotFound() {
  const { m } = useI18n();
  return (
    <EmptyState
      icon="compass"
      headingLevel={1}
      title={m.notFound.title}
      action={<ButtonLink to={paths.matches}>{m.notFound.action}</ButtonLink>}
    >
      <p>{m.notFound.body}</p>
    </EmptyState>
  );
}

const studioRoutes = [
  <Route key="list" path={paths.matches} element={<MatchListPage />} />,
  <Route key="match" path={paths.matchRoute} element={<MatchPage />} />,
  <Route key="media" path={paths.media} element={<MediaPage />} />,
  <Route key="ai" path={paths.ai} element={<McpPage />} />,
  <Route key="storage" path={paths.oldStorage} element={<Navigate to={paths.storage} replace />} />,
  <Route key="password" path={paths.password} element={<PasswordPage />} />,
  <Route key="devices" path={paths.devices} element={<DevicesPage />} />,
  <Route key="games" path={paths.games} element={<GamesPage />} />,
  <Route key="missing" path={paths.notFound} element={<NotFound />} />,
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
        data.settings === null && location.pathname !== paths.setup ? (
          <Navigate to={paths.setup} replace />
        ) : (
          <Routes>
            <Route path={paths.setup} element={<SetupPage state={data} />} />
            <Route path={paths.settings} element={<SettingsPage state={data} />} />
            <Route path={paths.uploads} element={<UploadsPage />} />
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
  if (auth.state === "logged_in" && (at === paths.login || at === paths.setup)) {
    return <Navigate to={safeNext(search.get("next"))} replace />;
  }
  if (auth.state === "logged_out" && at !== paths.login) {
    return <Navigate to={at === paths.setup ? paths.login : loginPath(location)} replace />;
  }
  if (auth.state === "setup_required" && at === paths.login) {
    return <Navigate to={paths.setup} replace />;
  }
  return (
    <Routes>
      <Route path={paths.login} element={<LoginPage />} />
      <Route path={paths.setup} element={<SetupAccountPage />} />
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
  const { game, linkGame } = useCurrentGame();
  const accent = useAccent(game);
  useEffect(() => {
    document.documentElement.dataset.accent = accent;
  }, [accent]);
  const theme = useTheme();
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    document.documentElement.style.colorScheme = THEMES[theme].colorScheme;
  }, [theme]);
  const withNav = !loggedOut && pathname !== paths.setup && pathname !== paths.login;
  return (
    <>
      <header className="topbar">
        <Link to={paths.matches} className="brand">
          <span className="brand-mark" aria-hidden="true" />
          <span className="brand-name">{m.app.name}</span>
        </Link>
        {withNav && (
          <nav
            className="topbar-nav"
            aria-label={m.app.nav}
            onFocus={(event) => {
              const link = event.target;
              const rail = event.currentTarget;
              if (!(link instanceof HTMLAnchorElement) || !link.matches(":focus-visible")) return;
              if (rail.scrollWidth <= rail.clientWidth) return;
              const railBox = rail.getBoundingClientRect();
              const linkBox = link.getBoundingClientRect();
              rail.scrollLeft +=
                linkBox.left - railBox.left - (rail.clientWidth - linkBox.width) / 2;
            }}
          >
            <NavLink
              to={listLink(linkGame)}
              className={({ isActive }) =>
                isActive || matchPath(paths.matchRoute, pathname) !== null
                  ? "nav-link active"
                  : "nav-link"
              }
              end
            >
              {m.app.replays}
            </NavLink>
            <NavLink to={paths.inGame(paths.media, linkGame)} className="nav-link">
              {m.app.media}
            </NavLink>
            <NavLink to={paths.inGame(paths.ai, linkGame)} className="nav-link">
              {m.app.mcp}
            </NavLink>
            {desktop && (
              <NavLink to={paths.uploads} className="nav-link">
                {m.app.uploads}
              </NavLink>
            )}
            {desktop && (
              <NavLink to={paths.settings} className="nav-link">
                {m.app.settings}
              </NavLink>
            )}
          </nav>
        )}
        {withNav && <GameSwitcher />}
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
