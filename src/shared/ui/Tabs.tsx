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
    <fieldset className="sunk flex flex-wrap gap-1 rounded-full p-[5px]">
      <legend className="sr-only">{label}</legend>
      {tabs.map(({ id, name, count }) => (
        <label
          key={id}
          className="presses flex h-[38px] items-center gap-2 rounded-full px-3.5 font-[550] min-[1100px]:px-4 text-quiet hover:text-text has-focus-visible:outline-2 has-focus-visible:outline-text has-checked:chosen has-checked:font-bold"
        >
          <input
            type="radio"
            name={group}
            checked={id === chosen}
            onChange={() => onChoose(id)}
            className="sr-only"
          />
          {name}{' '}
          <span className="text-sm tabular-nums max-[1100px]:sr-only">{count}</span>
        </label>
      ))}
    </fieldset>
  );
}
