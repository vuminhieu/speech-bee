import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "@/app";
import { logPageErrors } from "@/lib/page-errors";
import "@/styles/theme.css";

logPageErrors();

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
