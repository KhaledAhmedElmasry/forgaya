import { useId } from 'react';

type TabsProps<Id> = {
  /** What is chosen here, for a screen reader. */
  label: string;
  tabs: { id: Id; name: string; count: number }[];
  chosen: Id;
  onChoose: (id: Id) => void;
};

/** The parts of a list, with how much is in each. One of them shows. */
export function Tabs<Id extends string>({
  label,
  tabs,
  chosen,
  onChoose,
}: TabsProps<Id>) {
  const group = useId();

  return (
    <fieldset className="sunk flex flex-wrap gap-1 rounded-item p-[5px]">
      <legend className="sr-only">{label}</legend>
      {tabs.map(({ id, name, count }) => (
        <label
          key={id}
          className="presses flex h-[38px] items-center gap-2 rounded-[13px] px-4 font-semibold text-[15px] text-text/80 hover:text-text has-checked:text-main has-focus-visible:outline-2 has-focus-visible:outline-main has-checked:raised"
        >
          <input
            type="radio"
            name={group}
            checked={id === chosen}
            onChange={() => onChoose(id)}
            className="sr-only"
          />
          {name} <span className="text-[13px] opacity-75">{count}</span>
        </label>
      ))}
    </fieldset>
  );
}
