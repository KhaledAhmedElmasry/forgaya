import { useId } from 'react';

type SubfolderChoiceProps = {
  question: string;
  subfolders: string[];
  chosen: string | null;
  /** The answer to the other question, which can not be chosen twice. */
  taken: string | null;
  onChoose: (subfolder: string) => void;
};

export function SubfolderChoice({
  question,
  subfolders,
  chosen,
  taken,
  onChoose,
}: SubfolderChoiceProps) {
  const group = useId();

  return (
    <fieldset>
      <legend className="mb-4 font-bold text-xl">{question}</legend>
      <div className="flex flex-wrap gap-3">
        {subfolders.map((subfolder) => (
          <label
            key={subfolder}
            className="flex items-center gap-3 presses raised rounded-item px-4 py-3 wrap-anywhere has-enabled:hover:brightness-115 has-checked:text-main has-checked:outline-2 has-checked:outline-main has-disabled:opacity-40"
          >
            <input
              type="radio"
              name={group}
              checked={subfolder === chosen}
              disabled={subfolder === taken}
              onChange={() => onChoose(subfolder)}
              className="size-4 shrink-0 appearance-none rounded-full border-2 border-muted bg-deep checked:border-5 checked:border-main"
            />
            {subfolder}
          </label>
        ))}
      </div>
    </fieldset>
  );
}
