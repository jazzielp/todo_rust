import { useCallback, useEffect, useState } from "react";

export type Theme = "system" | "dark" | "light";

export const THEMES: readonly Theme[] = ["system", "dark", "light"];

/** Same key the inline script in index.html reads before first paint. */
const STORAGE_KEY = "todo-rust:theme";

function isExplicit(value: unknown): value is "dark" | "light" {
  return value === "dark" || value === "light";
}

function readStoredTheme(): Theme {
  try {
    const stored = localStorage.getItem(STORAGE_KEY);
    return isExplicit(stored) ? stored : "system";
  } catch {
    return "system";
  }
}

function storeTheme(theme: Theme) {
  try {
    if (theme === "system") localStorage.removeItem(STORAGE_KEY);
    else localStorage.setItem(STORAGE_KEY, theme);
  } catch {
    // Storage unavailable: the choice still applies for this session.
  }
}

/**
 * `system` is the absence of `data-theme` on <html>; CSS then follows
 * `prefers-color-scheme`. `dark` and `light` pin the attribute.
 */
function applyTheme(theme: Theme) {
  const root = document.documentElement;
  if (isExplicit(theme)) root.dataset.theme = theme;
  else delete root.dataset.theme;
}

export function useTheme() {
  const [theme, setThemeState] = useState<Theme>(readStoredTheme);

  useEffect(() => {
    applyTheme(theme);
  }, [theme]);

  const setTheme = useCallback((next: Theme) => {
    setThemeState(next);
    storeTheme(next);
  }, []);

  return { theme, setTheme };
}
