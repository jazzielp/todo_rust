import { useState, type KeyboardEvent } from "react";
import type { Task } from "../../../api/tasks";

interface TaskItemProps {
  task: Task;
  onToggle: () => void;
  /** Resolves to `true` when the new title was accepted. */
  onRename: (title: string) => Promise<boolean>;
  onDelete: () => void;
}

export function TaskItem({ task, onToggle, onRename, onDelete }: TaskItemProps) {
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState(task.title);

  function startEditing() {
    setDraft(task.title);
    setEditing(true);
  }

  async function commit() {
    if (draft === task.title || (await onRename(draft))) setEditing(false);
  }

  function handleKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === "Enter") void commit();
    if (event.key === "Escape") setEditing(false);
  }

  const className = `task-item${task.completed ? " task-item--completed" : ""}`;

  return (
    <li className={className}>
      <input
        type="checkbox"
        checked={task.completed}
        onChange={onToggle}
        aria-label={`Mark "${task.title}" as ${task.completed ? "active" : "completed"}`}
      />
      {editing ? (
        <input
          className="task-item__edit"
          value={draft}
          onChange={(event) => setDraft(event.currentTarget.value)}
          onKeyDown={handleKeyDown}
          onBlur={() => void commit()}
          aria-label="Edit task title"
          autoFocus
        />
      ) : (
        <span className="task-item__title" onDoubleClick={startEditing}>
          {task.title}
        </span>
      )}
      {!editing && (
        <button className="button" type="button" onClick={startEditing}>
          Edit
        </button>
      )}
      <button className="button button--danger" type="button" onClick={onDelete}>
        Delete
      </button>
    </li>
  );
}
