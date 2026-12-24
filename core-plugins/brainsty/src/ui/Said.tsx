interface Props {
  readonly text: string;
  readonly urgent?: boolean;
}

export default function Said({ text, urgent = false }: Props) {
  return (
    <p
      role={urgent ? "alert" : "status"}
      className={`grid h-full place-items-center px-6 text-center text-[12.5px] ${
        urgent ? "text-urgent" : "text-faint"
      }`}
    >
      {text}
    </p>
  );
}
