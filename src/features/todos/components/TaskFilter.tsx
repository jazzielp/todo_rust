import { FILTERS, type Filter } from "../filter";

interface TaskFilterProps {
  filter: Filter;
  activeCount: number;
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
    <footer className="task-filter">
      <span className="task-filter__count">
        {activeCount} {activeCount === 1 ? "item" : "items"} left
      </span>
      <div className="task-filter__options" role="group" aria-label="Filter tasks">
        {FILTERS.map((option) => (
          <button
            key={option}
            type="button"
            className={`button${option === filter ? " button--selected" : ""}`}
            aria-pressed={option === filter}
            onClick={() => onFilterChange(option)}
          >
            {LABELS[option]}
          </button>
        ))}
      </div>
      <button
        className="button"
        type="button"
        onClick={onClearCompleted}
        disabled={!hasCompleted}
      >
        Clear completed
      </button>
    </footer>
  );
}
