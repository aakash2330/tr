import { useEffect, useRef } from "react";
import { createChart, CandlestickSeries } from "lightweight-charts";

const CandlestickChart = () => {
  const chartContainerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!chartContainerRef.current) return;

    const chart = createChart(chartContainerRef.current, {
      width: chartContainerRef.current.clientWidth,
      height: 400,
      layout: {
        background: { color: "#ffffff" },
        textColor: "#000",
      },
      grid: {
        vertLines: { color: "#eee" },
        horzLines: { color: "#eee" },
      },
      timeScale: { borderColor: "#ccc" },
      rightPriceScale: { borderColor: "#ccc" },
    });

    const candleSeries = chart.addSeries(CandlestickSeries, {
      upColor: "#26a69a",
      downColor: "#ef5350",
      borderDownColor: "#ef5350",
      borderUpColor: "#26a69a",
      wickDownColor: "#ef5350",
      wickUpColor: "#26a69a",
    });

    candleSeries.setData([
      { time: "2024-01-01", open: 100, high: 110, low: 90, close: 105 },
      { time: "2024-01-02", open: 105, high: 120, low: 100, close: 115 },
      { time: "2024-01-03", open: 115, high: 118, low: 108, close: 110 },
      { time: "2024-01-04", open: 110, high: 130, low: 109, close: 128 },
      { time: "2024-01-05", open: 128, high: 135, low: 120, close: 130 },
      { time: "2024-01-06", open: 130, high: 138, low: 125, close: 134 },
      { time: "2024-01-07", open: 134, high: 140, low: 130, close: 138 },
      { time: "2024-01-08", open: 138, high: 145, low: 135, close: 142 },
      { time: "2024-01-09", open: 142, high: 148, low: 138, close: 144 },
      { time: "2024-01-10", open: 144, high: 150, low: 140, close: 147 },
      { time: "2024-01-11", open: 147, high: 152, low: 143, close: 150 },
      { time: "2024-01-12", open: 150, high: 154, low: 145, close: 149 },
      { time: "2024-01-13", open: 149, high: 153, low: 147, close: 151 },
      { time: "2024-01-14", open: 151, high: 160, low: 150, close: 158 },
      { time: "2024-01-15", open: 158, high: 166, low: 155, close: 160 },
      { time: "2024-01-16", open: 160, high: 168, low: 158, close: 165 },
      { time: "2024-01-17", open: 165, high: 170, low: 160, close: 167 },
      { time: "2024-01-18", open: 167, high: 175, low: 165, close: 172 },
      { time: "2024-01-19", open: 172, high: 178, low: 170, close: 176 },
      { time: "2024-01-20", open: 176, high: 182, low: 172, close: 180 },
      { time: "2024-01-21", open: 180, high: 185, low: 175, close: 178 },
      { time: "2024-01-22", open: 178, high: 182, low: 170, close: 171 },
      { time: "2024-01-23", open: 171, high: 176, low: 168, close: 170 },
      { time: "2024-01-24", open: 170, high: 174, low: 165, close: 168 },
      { time: "2024-01-25", open: 168, high: 173, low: 162, close: 164 },
      { time: "2024-01-26", open: 164, high: 170, low: 160, close: 167 },
      { time: "2024-01-27", open: 167, high: 175, low: 165, close: 173 },
      { time: "2024-01-28", open: 173, high: 178, low: 170, close: 176 },
      { time: "2024-01-29", open: 176, high: 182, low: 173, close: 181 },
      { time: "2024-01-30", open: 181, high: 188, low: 178, close: 185 },
      { time: "2024-01-31", open: 185, high: 190, low: 182, close: 188 },
      { time: "2024-02-01", open: 188, high: 194, low: 185, close: 192 },
      { time: "2024-02-02", open: 192, high: 198, low: 190, close: 196 },
      { time: "2024-02-03", open: 196, high: 202, low: 194, close: 200 },
      { time: "2024-02-04", open: 200, high: 206, low: 198, close: 204 },
      { time: "2024-02-05", open: 204, high: 210, low: 200, close: 207 },
      { time: "2024-02-06", open: 207, high: 212, low: 205, close: 210 },
      { time: "2024-02-07", open: 210, high: 216, low: 208, close: 214 },
      { time: "2024-02-08", open: 214, high: 220, low: 212, close: 218 },
      { time: "2024-02-09", open: 218, high: 225, low: 215, close: 223 },
    ]);

    const resizeObserver = new ResizeObserver(() => {
      if (chartContainerRef.current) {
        chart.applyOptions({ width: chartContainerRef.current.clientWidth });
      }
    });

    resizeObserver.observe(chartContainerRef.current);

    return () => {
      resizeObserver.disconnect();
      chart.remove();
    };
  }, []);

  return (
    <div ref={chartContainerRef} style={{ width: "100%", height: "400px" }} />
  );
};

export default CandlestickChart;
