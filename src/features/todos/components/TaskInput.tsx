import { useState, type FormEvent } from "react";

interface TaskInputProps {
  /** Resolves to `true` when the task was accepted. */
  onAdd: (title: string) => Promise<boolean>;
}

export function TaskInput({ onAdd }: TaskInputProps) {
  const [title, setTitle] = useState("");

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (await onAdd(title)) setTitle("");
  }

  return (
    <form className="task-input" onSubmit={handleSubmit}>
      <input
        className="task-input__field"
        value={title}
        onChange={(event) => setTitle(event.currentTarget.value)}
        placeholder="What needs to be done?"
        aria-label="New task title"
        autoFocus
      />
      <button className="button button--primary" type="submit">
        Add
      </button>
    </form>
  );
}
