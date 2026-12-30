type SwitchProps = {
  isOn: boolean;
  onChange: (isOn: boolean) => void;
  /** Says what it is for, if no `aria-labelledby` does. */
  label?: string;
  labelledBy?: string;
  describedBy?: string;
};

/** Turns something on or off at once. */
export function Switch({ isOn, onChange, label, labelledBy, describedBy }: SwitchProps) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={isOn}
      aria-label={label}
      aria-labelledby={labelledBy}
      aria-describedby={describedBy}
      onClick={() => onChange(!isOn)}
      className="switch presses-little sunk relative h-[30px] w-[54px] shrink-0 rounded-full hover:brightness-125"
    >
      <span className="switch-knob absolute top-1 left-1 size-[22px] rounded-full" />
    </button>
  );
}
