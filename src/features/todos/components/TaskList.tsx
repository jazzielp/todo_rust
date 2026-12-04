import type { Task } from "../../../api/tasks";
import { TaskItem } from "./TaskItem";

interface TaskListProps {
  tasks: Task[];
  onToggle: (id: string) => void;
  onRename: (id: string, title: string) => Promise<boolean>;
  onDelete: (id: string) => void;
}

export function TaskList({ tasks, onToggle, onRename, onDelete }: TaskListProps) {
  if (tasks.length === 0) {
    return <p className="task-list__empty">Nothing here.</p>;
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
