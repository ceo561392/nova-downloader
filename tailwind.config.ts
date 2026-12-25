import type { Config } from "tailwindcss";

const config: Config = {
  darkMode: ["class"],
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        background: "#09090B",
        sidebar: "#101014",
        card: "#18181B",
        border: "rgba(255, 255, 255, 0.08)",
        accent: {
          primary: "#10B981",
          secondary: "#06B6D4",
        },
        text: {
          primary: "#FAFAFA",
          secondary: "#A1A1AA",
        },
      },
      borderRadius: {
        xl: "12px",
        "2xl": "16px",
      },
      fontFamily: {
        sans: [
          "Inter",
          "Noto Sans Thai",
          "Segoe UI Variable",
          "Segoe UI",
          "system-ui",
          "sans-serif",
        ],
        mono: ["JetBrains Mono", "Cascadia Code", "Consolas", "monospace"],
      },
      boxShadow: {
        subtle: "0 4px 24px -4px rgba(0, 0, 0, 0.45)",
        glow: "0 0 24px -6px rgba(16, 185, 129, 0.35)",
      },
    },
  },
  plugins: [],
};

export default config;
