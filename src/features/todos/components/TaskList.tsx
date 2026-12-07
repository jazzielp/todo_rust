import type { Task } from "../../../api/tasks";
import type { Filter } from "../filter";
import { TaskItem } from "./TaskItem";

export type TaskListState =
  | { status: "loading" }
  | { status: "error"; message: string }
  | { status: "ready"; tasks: Task[] };

interface TaskListProps {
  state: TaskListState;
  emptyFilter: Filter;
  onRetry: () => void;
  onToggle: (id: string) => void;
  onRename: (id: string, title: string) => Promise<boolean>;
  onDelete: (id: string) => void;
}

const EMPTY_COPY: Record<Filter, { title: string; hint: string }> = {
  all: {
    title: "No tasks yet",
    hint: "Add your first task using the field above.",
  },
  active: {
    title: "No active tasks",
    hint: "You’re caught up. Switch to Completed to see what’s done.",
  },
  completed: {
    title: "No completed tasks",
    hint: "Mark an active task complete to see it here.",
  },
};

export function TaskList({
  state,
  emptyFilter,
  onRetry,
  onToggle,
  onRename,
  onDelete,
}: TaskListProps) {
  if (state.status === "loading") {
    return (
      <div className="task-list task-list__state">
        <p className="task-list__state-title" role="status">
          Loading tasks…
        </p>
        <div className="task-list__skeleton" aria-hidden="true">
          <span />
          <span />
        </div>
      </div>
    );
  }

  if (state.status === "error") {
    return (
      <div className="task-list task-list__state task-list__state--error">
        <div role="alert">
          <p className="task-list__state-title">Could not load tasks</p>
          <p className="task-list__state-detail">{state.message}</p>
        </div>
        <button className="button" type="button" onClick={onRetry}>
          Retry
        </button>
      </div>
    );
  }

  const { tasks } = state;
  if (tasks.length === 0) {
    const { title, hint } = EMPTY_COPY[emptyFilter];

    return (
      <div className="task-list task-list__state">
        <div role="status">
          <p className="task-list__state-title">{title}</p>
          <p className="task-list__state-detail">{hint}</p>
        </div>
      </div>
    );
  }

  return (
    <ul className="task-list">
      {tasks.map((task) => (
        <TaskItem
          key={task.id}
          task={task}
          onToggle={() => onToggle(task.id)}
          onRename={(title) => onRename(task.id, title)}
          onDelete={() => onDelete(task.id)}
        />
      ))}
    </ul>
  );
}
