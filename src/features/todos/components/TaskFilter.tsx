import { FILTERS, type Filter } from "../filter";

interface TaskFilterProps {
  filter: Filter;
  activeCount: number | null;
  hasCompleted: boolean;
  onFilterChange: (filter: Filter) => void;
  onClearCompleted: () => void;
}

const LABELS: Record<Filter, string> = {
  all: "All",
  active: "Active",
  completed: "Completed",
};

export function TaskFilter({
  filter,
  activeCount,
  hasCompleted,
  onFilterChange,
  onClearCompleted,
}: TaskFilterProps) {
  return (
    <div className="task-filter">
      <div className="task-filter__options" role="group" aria-label="Filter tasks">
        {FILTERS.map((option) => (
          <button
            key={option}
            type="button"
            className="button button--filter"
            aria-pressed={option === filter}
            onClick={() => onFilterChange(option)}
          >
            {LABELS[option]}
          </button>
        ))}
      </div>
      <span className="task-filter__count" role="status">
        {activeCount === null
          ? "Tasks left: —"
          : `${activeCount} ${activeCount === 1 ? "task" : "tasks"} left`}
      </span>
      <button
        className="button"
        type="button"
        onClick={onClearCompleted}
        disabled={!hasCompleted}
      >
        Clear completed
      </button>
    </div>
  );
}
