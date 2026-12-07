import { THEMES, type Theme } from "./useTheme";

interface ThemeSwitcherProps {
  theme: Theme;
  onThemeChange: (theme: Theme) => void;
}

const LABELS: Record<Theme, string> = {
  system: "System",
  dark: "Dark",
  light: "Light",
};

export function ThemeSwitcher({ theme, onThemeChange }: ThemeSwitcherProps) {
  return (
    <div className="theme-switcher" role="group" aria-label="Theme">
      {THEMES.map((option) => (
        <button
          key={option}
          type="button"
          className="button theme-switcher__option"
          aria-pressed={option === theme}
          onClick={() => onThemeChange(option)}
        >
          {LABELS[option]}
        </button>
      ))}
    </div>
  );
}
