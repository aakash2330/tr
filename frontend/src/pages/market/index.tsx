import CandlestickChart, {
  type CandleData,
  type CandlestickChartHandle,
} from "@/components/charts";
import { useQuery } from "@tanstack/react-query";
import { useParams } from "react-router";
import axios from "axios";
import { z } from "zod";
import { useRef, useCallback } from "react";
import { useWebSocket } from "./ws";
import type { Time } from "lightweight-charts";
import { Book } from "./components/book";

export const BackendCandleDataSchema = z.object({
  t: z.number(), // timestamp in milliseconds
  s: z.string(), // symbol
  c: z.number(), // close price
  o: z.number(), // open price
  h: z.number(), // high price
  l: z.number(), // low price
  n: z.number(), // trade volume / count
});

export const BackendCandleDataArraySchema = z.array(BackendCandleDataSchema);

export function MarketPage() {
  const params = useParams();
  const marketId = params.marketId;
  const query = useQuery({
    queryKey: ["market"],
    queryFn: async () => {
      const res = await axios.get(
        `${import.meta.env.VITE_API_URL}/market?symbol=${marketId}&interval=1m&range=1m`,
      );
      const validatedData = BackendCandleDataArraySchema.parse(res.data);
      const data = validatedData.map((d) => {
        return {
          time: d.t,
          open: d.o,
          high: d.h,
          low: d.l,
          close: d.c,
        };
      });
      return data as CandleData;
    },
  });

  const chartRef = useRef<CandlestickChartHandle>(null);

  const handleWebSocketMessage = useCallback(
    (message: z.infer<typeof BackendCandleDataSchema>) => {
      if (chartRef.current) {
        chartRef.current.appendBar({
          time: message.t as Time,
          open: message.o,
          high: message.h,
          low: message.l,
          close: message.c,
        });
      }
    },
    [],
  );

  useWebSocket(handleWebSocketMessage);

  if (!query.data?.length) {
    return <></>;
  }
  return (
    <>
      <CandlestickChart ref={chartRef} data={query.data}></CandlestickChart>
      <Book></Book>
    </>
  );
}
