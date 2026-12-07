import { ThemeSwitcher } from "./features/theme/ThemeSwitcher";
import { useTheme } from "./features/theme/useTheme";
import { TodoContainer } from "./features/todos/TodoContainer";
import "./App.css";

function App() {
  const { theme, setTheme } = useTheme();

  return (
    <TodoContainer
      headerAction={<ThemeSwitcher theme={theme} onThemeChange={setTheme} />}
    />
  );
}

export default App;
