import { NavLink } from "react-router";

export function Markets() {
  return (
    <ul>
      <NavLink to="/market/BTCUSDT" end>
        <li>BTC_USD</li>
      </NavLink>
    </ul>
  );
}
