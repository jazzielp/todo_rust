import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { errorMessage, tasksApi, type Task } from "../../api/tasks";
import { applyFilter, type Filter } from "./filter";
import { TaskFilter } from "./components/TaskFilter";
import { TaskInput } from "./components/TaskInput";
import { TaskList, type TaskListState } from "./components/TaskList";

interface TodoContainerProps {
  /** Rendered beside the title (e.g. app-level settings); owned by the caller. */
  headerAction?: ReactNode;
}

/** Owns UI state and talks to the backend; renders only presentational components. */
export function TodoContainer({ headerAction }: TodoContainerProps) {
  const [load, setLoad] = useState<TaskListState>({ status: "loading" });
  const [loadAttempt, setLoadAttempt] = useState(0);
  const [filter, setFilter] = useState<Filter>("all");
  const [error, setError] = useState<string | null>(null);
  const composer = useRef<HTMLFieldSetElement>(null);
  const ready = load.status === "ready";

  const run = useCallback(async (action: () => Promise<Task[]>) => {
    try {
      setLoad({ status: "ready", tasks: await action() });
      setError(null);
      return true;
    } catch (err) {
      setError(errorMessage(err));
      return false;
    }
  }, []);

  useEffect(() => {
    let ignore = false;
    void tasksApi.list().then(
      (tasks) => {
        if (!ignore) setLoad({ status: "ready", tasks });
      },
      (err: unknown) => {
        if (!ignore) setLoad({ status: "error", message: errorMessage(err) });
      },
    );
    return () => {
      ignore = true;
    };
  }, [loadAttempt]);

  useEffect(() => {
    if (ready && document.activeElement === document.body) {
      composer.current?.querySelector("input")?.focus();
    }
  }, [ready]);

  function retryLoad() {
    setLoad({ status: "loading" });
    setLoadAttempt((attempt) => attempt + 1);
  }

  const tasks = ready ? load.tasks : null;
  const activeCount = tasks?.filter((task) => !task.completed).length ?? null;
  const hasCompleted =
    tasks !== null && activeCount !== null && tasks.length > activeCount;
  const results = ready ? { ...load, tasks: applyFilter(load.tasks, filter) } : load;

  return (
    <main className="todo">
      <header className="todo__header">
        <h1 className="todo__title">Todo Rust</h1>
        {headerAction}
      </header>
      <fieldset ref={composer} className="todo__composer" disabled={!ready}>
        <TaskInput onAdd={(title) => run(() => tasksApi.add(title))} />
      </fieldset>
      <TaskFilter
        filter={filter}
        activeCount={activeCount}
        hasCompleted={hasCompleted}
        onFilterChange={setFilter}
        onClearCompleted={() => run(tasksApi.clearCompleted)}
      />
      {error && (
        <p className="todo__error" role="alert">
          {error}
        </p>
      )}
      <TaskList
        state={results}
        emptyFilter={tasks?.length ? filter : "all"}
        onRetry={retryLoad}
        onToggle={(id) => run(() => tasksApi.toggle(id))}
        onRename={(id, title) => run(() => tasksApi.rename(id, title))}
        onDelete={(id) => run(() => tasksApi.remove(id))}
      />
    </main>
  );
}
