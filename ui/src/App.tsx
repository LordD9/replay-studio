import { Link, Route, Routes } from "react-router";
import { MatchListPage } from "./pages/MatchListPage";
import { MatchPage } from "./pages/MatchPage";

export function App() {
  return (
    <>
      <nav className="topbar">
        <Link to="/" className="brand">
          Replay Studio
        </Link>
      </nav>
      <main>
        <Routes>
          <Route path="/" element={<MatchListPage />} />
          <Route path="/matches/:game/:id" element={<MatchPage />} />
          <Route
            path="*"
            element={
              <p>
                Page not found. <Link to="/">All matches</Link>
              </p>
            }
          />
        </Routes>
      </main>
    </>
  );
}
