import { Routes, Route } from "react-router";
import { LandingPage } from "./pages/landing";
import { MarketPage } from "./pages/market";

export default function App() {
  return (
    <Routes>
      <Route path="/" element={<LandingPage />} />
      <Route path="market/:marketId" element={<MarketPage />} />
    </Routes>
  );
}
