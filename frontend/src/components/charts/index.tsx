import { forwardRef, useEffect, useImperativeHandle, useRef } from "react";
import {
  createChart,
  CandlestickSeries,
  type CandlestickData,
  type WhitespaceData,
  type Time,
  type IChartApi,
} from "lightweight-charts";

export type CandleData = (CandlestickData<Time> | WhitespaceData<Time>)[];
type CandleSeries = ReturnType<IChartApi["addSeries"]>;

export type CandlestickChartHandle = {
  appendBar: (bar: CandlestickData<Time>) => void;
};

const CandlestickChart = forwardRef<
  CandlestickChartHandle,
  { data: CandleData }
>(({ data }, ref) => {
  const chartContainerRef = useRef<HTMLDivElement>(null);
  const chartRef = useRef<IChartApi | null>(null);
  const seriesRef = useRef<CandleSeries | null>(null);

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

    candleSeries.setData(data);
    chartRef.current = chart;
    seriesRef.current = candleSeries;

    const resizeObserver = new ResizeObserver(() => {
      if (chartContainerRef.current) {
        chart.applyOptions({ width: chartContainerRef.current.clientWidth });
      }
    });

    resizeObserver.observe(chartContainerRef.current);

    return () => {
      resizeObserver.disconnect();
      chart.remove();
      chartRef.current = null;
      seriesRef.current = null;
    };
    // create chart once
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Keep series in sync if the initial data prop changes
  useEffect(() => {
    if (!seriesRef.current || !data?.length) return;
    seriesRef.current.setData(data);
  }, [data]);

  useImperativeHandle(
    ref,
    () => ({
      appendBar: (bar: CandlestickData<Time>) => {
        if (!seriesRef.current) return;
        seriesRef.current.update(bar);
        chartRef.current?.timeScale().scrollToRealTime();
      },
    }),
    []
  );

  return (
    <div ref={chartContainerRef} style={{ width: "100%", height: "400px" }} />
  );
});

export default CandlestickChart;
