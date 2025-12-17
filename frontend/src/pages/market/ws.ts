import { useEffect, useState } from "react";
import { z } from "zod";
import { BackendCandleDataSchema } from "./index";

export function useWebSocket(
  onMessage?: (data: z.infer<typeof BackendCandleDataSchema>) => void,
) {
  const [socket, setSocket] = useState<WebSocket | null>(null);
  const [messages, setMessages] = useState<
    z.infer<typeof BackendCandleDataSchema>[]
  >([]);

  useEffect(() => {
    const ws = new WebSocket(`${import.meta.env.VITE_WS_URL}/ws`);

    ws.onopen = () => {
      setSocket(ws);
      ws.send(
        JSON.stringify({
          event: "subscribe",
          data: {
            symbol: "btc-usd",
            interval: "1m",
          },
        }),
      );
    };

    ws.onmessage = (event) => {
      try {
        const parsedData = JSON.parse(event.data);
        const validatedData = BackendCandleDataSchema.parse(parsedData);
        setMessages((prevMessages) => [...prevMessages, validatedData]);
        onMessage?.(validatedData);
        console.log({ validatedData });
      } catch (error) {
        console.error("Failed to parse or validate WebSocket message:", error);
      }
    };

    ws.onclose = () => {
      console.log("WebSocket connection closed.");
      setSocket(null);
    };

    ws.onerror = (error) => {
      console.error("WebSocket error:", error);
    };

    return () => {
      if (ws.readyState === WebSocket.OPEN) {
        ws.close();
      }
    };
  }, [onMessage]);

  const sendMessage = () => {
    if (socket && socket.readyState === WebSocket.OPEN) {
      socket.send("Hello from React!");
    }
  };

  return { messages, sendMessage };
}
