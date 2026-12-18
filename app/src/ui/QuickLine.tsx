import { useEffect, useRef, useState } from "react";
import { tellWindows } from "../api/events";
import { capture, type Parsed, read } from "../capturing";
import { whenLabel } from "../format";
import { fill, t } from "../locales";
import { saidPlainly } from "../refusal";
import Glyph from "./Glyph";

const SETTLES = 120;

interface Read {
  of: string;
  seen: Parsed;
}

export default function QuickLine() {
  const [text, setText] = useState("");
  const [last, setLast] = useState<Read | null>(null);
  const [problem, setProblem] = useState<string | null>(null);
  const sending = useRef(false);
  const shown = useRef(text);
  shown.current = text;

  useEffect(() => {
    if (!text.trim()) {
      setLast(null);
      return;
    }
    const timer = setTimeout(() => {
      read(text)
        .then((seen) => setLast({ of: text, seen }))
        .catch(() => setLast(null));
    }, SETTLES);
    return () => clearTimeout(timer);
  }, [text]);

  const submit = () => {
    const sent = text;
    if (!sent.trim() || sending.current) return;
    sending.current = true;
    setProblem(null);
    capture(sent, {})
      .then(() => {
        void tellWindows("captured");
        if (shown.current === sent) setText("");
      })
      .catch((caught) => setProblem(saidPlainly(caught)))
      .finally(() => {
        sending.current = false;
      });
  };

  const seen = last?.of === text ? last.seen : null;
  const understood = seen ? said(seen) : null;

  return (
    <div className="mt-1.5">
      <form
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
        className="flex h-[30px] items-center gap-2 rounded-md border border-line px-2.5 text-faint focus-within:border-accent"
      >
        <Glyph name="plus" className="h-[12px] w-[12px] shrink-0" />
        <input
          value={text}
          placeholder={t("quickLine")}
          aria-label={t("quickLineLabel")}
          onChange={(e) => {
            setText(e.target.value);
            if (problem) setProblem(null);
          }}
          onKeyDown={(e) => {
            if (e.key !== "Escape" || !text) return;
            e.preventDefault();
            e.stopPropagation();
            setText("");
            setProblem(null);
          }}
          className="min-w-0 flex-1 bg-transparent text-[12.5px] text-ink outline-none placeholder:text-faint"
        />
      </form>
      {understood && (
        <p aria-live="polite" className="flex flex-wrap gap-x-1.5 px-1 pt-1 text-[11.5px]">
          {understood.title && (
            <span className="min-w-0 truncate text-soft">{understood.title}</span>
          )}
          {understood.when && <span className="text-accent">{understood.when}</span>}
          {understood.due && <span className="text-accent">{understood.due}</span>}
        </p>
      )}
      {problem && (
        <p role="alert" className="px-1 pt-1 text-[11.5px] text-urgent">
          {problem}
        </p>
      )}
    </div>
  );
}

interface Said {
  title: string;
  when?: string;
  due?: string;
}

function said(seen: Parsed): Said | null {
  const when = seen.date ? whenLabel(seen.date) : undefined;
  const due = seen.deadline ? fill("quickLineDue", whenLabel(seen.deadline)) : undefined;
  return when || due ? { title: seen.title.trim(), when, due } : null;
}
