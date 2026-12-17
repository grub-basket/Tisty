import {
  type AnswerOf,
  type ArgsOf,
  type Attached,
  BRINGING,
  type Bridge,
  type Bringing,
  type Drawn,
  type Folder,
  type List,
  type Name,
  type Paper,
  type Photo,
  SCAN,
  SCAN_ASK,
  SCAN_CANCEL,
  type Standing,
  type Task,
  type Urgency,
} from "./bridge";
import { civilOf, midnight } from "./when";

type Held = Attached & { readonly in: string };
type Doc = Omit<Drawn, "attachments" | "place"> & {
  readonly folder: string;
  readonly attached: readonly Held[];
};

export interface Options {
  readonly offline?: boolean;
  readonly joined?: boolean;
  readonly needs?: string | null;
  readonly unwritable?: boolean;
  readonly pace?: number;
  readonly now?: () => Date;
}

export interface Simulation {
  readonly bridge: Bridge;
  offline(on: boolean): void;
  readonly tasks: Map<string, Task>;
  readonly waiting: () => number;
}

const dayOf = (now: Date, days: number, hour = 0, minute = 0): Date =>
  new Date(now.getFullYear(), now.getMonth(), now.getDate() + days, hour, minute);

const pad = (n: number) => String(n).padStart(2, "0");

const civil = (at: Date) => `${at.getFullYear()}-${pad(at.getMonth() + 1)}-${pad(at.getDate())}`;

const spec = (at: Date, timed: boolean) => ({
  at: timed ? at.toISOString() : `${civil(at)}T00:00:00`,
  tz: "America/Santiago",
  floating: !timed,
  has_time: timed,
});

const LISTS: List[] = [
  { id: "l-casa", name: "Casa", order: "a", color: "green" },
  { id: "l-trabajo", name: "Trabajo", order: "b", color: "blue" },
  { id: "l-personal", name: "Personal", order: "c", color: "amber" },
  { id: "l-tramites", name: "Trámites", order: "d", color: "pink" },
];

const steps = (texts: string[], done: number) =>
  texts.map((text, at) => ({ id: `s${at}`, text, done: at < done, order: String(at) }));

const tasksOf = (now: Date): Task[] => {
  const task = (one: Partial<Task> & Pick<Task, "id" | "title">): Task => ({
    status: "open",
    priority: "unset",
    order: one.id,
    ...one,
  });
  return [
    task({
      id: "t1",
      title: "Pagar la cuenta de la luz",
      list: "l-casa",
      date: spec(dayOf(now, -1, 18), true),
      reminders: [spec(dayOf(now, -1, 18), true)],
    }),
    task({
      id: "t2",
      title: "Revisar el presupuesto de la reforma del baño",
      list: "l-casa",
      date: spec(dayOf(now, 0), false),
      reminders: [spec(dayOf(now, 0, 17, 30), true)],
      deadline: spec(dayOf(now, 2), false),
      description:
        "Comparar las dos cotizaciones antes del viernes. La de cerámica incluye la mano de obra; la otra no.",
      steps: steps(
        [
          "Pedir la segunda cotización",
          "Medir el muro de la ducha",
          "Comparar materiales y mano de obra",
          "Elegir la cerámica",
          "Confirmar la fecha con el maestro",
        ],
        2,
      ),
    }),
    task({ id: "t3", title: "Llamar al dentista para cambiar la hora", list: "l-personal" }),
    task({
      id: "t4",
      title: "Mandar el informe semanal",
      list: "l-trabajo",
      date: spec(dayOf(now, 0, 9), true),
      reminders: [spec(dayOf(now, 0, 9), true)],
    }),
    task({
      id: "t5",
      title: "Renovar el carnet de conducir",
      list: "l-tramites",
      date: spec(dayOf(now, 2), false),
      steps: steps(["Sacar hora", "Foto", "Pagar el derecho"], 1),
    }),
    task({
      id: "t6",
      title: "Comprar los regalos de Navidad",
      list: "l-personal",
      date: spec(dayOf(now, 5), false),
    }),
    task({
      id: "t7",
      title: "Cambiar el filtro del agua",
      list: "l-casa",
      date: spec(dayOf(now, 3), false),
    }),
    task({
      id: "t8",
      title: "Preparar la reunión del lunes",
      list: "l-trabajo",
      date: spec(dayOf(now, 5), false),
    }),
  ];
};

const FOLDERS: Folder[] = [
  { id: "f-casa", name: "Casa", color: "green" },
  { id: "f-trabajo", name: "Trabajo", color: "blue" },
  { id: "f-personal", name: "Personal", color: "amber" },
  { id: "f-tramites", name: "Trámites", color: "pink" },
];

// A tiled picture in sand, so a drawn attachment shows without a file behind it.
const SAMPLE =
  "iVBORw0KGgoAAAANSUhEUgAAAUAAAADICAIAAAAWZq/8AAADtklEQVR42u3TUQkAIBBEQft/msAIJvDLDOaxxIKcDFhg3Httzf7knT2ePF7en7zNwLy8AjYwL6+ADczLK2AD8wrYwLy8AjYwL6+ADczLK2AHzStgA/PyCtjAvLwCNjCvgA3MyytgA/PyCtjAvLwCNjCvgA3MyytgA/PyCtjAvLwC5uUVsIF5eQVsYF5eARuYV8AG5uUVsIF5eQVsYF5eATtoXgEbmJdXwAbm5RWwgXl5BczLK2AD8/IK2MC8vAI2MK+ADczLK2AD8/IK2MC8vAJ20LwCNjAvr4ANzMsbCdhH8/LW9QqYl1fABublFbCBeXkFbGBeARuYl1fABublFbCBeXkF7KB5BWxgXl4BG5iXV8AG5hWwgXl5BWxgXl4BG5iXV8AG5hWwgXl5BWxgXl4BG5iXV8C8vAI2MC+vgA3MyytgA/MK2MC8vAI2MC+vgA3MyytgB80rYAPz8grYwLy8AjYwL6+AeXkFbGBeXgEbmJdXwAbmFbCBeXkFbGBeXgEbmJdXwA6aV8AG5uUVsIF5eTMB+2he3rpeAfPyCtjAvLwCNjAvr4ANzCtgA/PyCtjAvLwCNjAvr4AdNK+ADczLK2AD8/IK2MC8AjYwL6+ADczLK2AD8/IK2MC8AjYwL6+ADczLK2AD8/IKmJdXwAbm5RWwgXl5BWxgXgEbmJdXwAbm5RWwgXl5BeygeQVsYF5eARuYl1fABublFTAvr4ANzMsrYAPz8grYwLwCNjAvr4ANzMsrYAPz8grYQfMK2MC8vAI2MC9vJmAfzctb1ytgXl4BG5iXV8AG5uUVsIF5BWxgXl4BG5iXV8AG5uUVsIPmFbCBeXkFbGBeXgEbmFfABublFbCBeXkFbGBeXgEbmFfABublFbCBeXkFbGBeXgHz8grYwLy8AjYwL6+ADcwrYAPz8grYwLy8AjYwL6+AHTSvgA3MyytgA/PyCtjAvLwC5uUVsIF5eQVsYF5eARuYV8AG5uUVsIF5eQVsYF5eATtoXgEbmJdXwAbm5c0E7KN5eet6BczLK2AD8/IK2MC8vAI2MK+ADczLK2AD8/IK2MC8vAJ20LwCNjAvr4ANzMsrYAPzCtjAvLwCNjAvr4ANzMsrYAPzCtjAvLwCNjAvr4ANzMsrYF5eARuYl1fABublFbCBeQVsYF5eARuYl1fABublFbCD5hWwgXl5BWxgXl4BG5iXV8C8vAI2MC+vgA3MyytgA/MK2MC8vAI2MC+vgA3MyytgB80rYAPz8grYwLy8kXcBQkRw8dBcwWEAAAAASUVORK5CYII=";

const told = (one: Bringing) => {
  if (typeof window !== "undefined")
    window.dispatchEvent(new CustomEvent(BRINGING, { detail: one }));
};

const page = (title: string, ...blocks: string[]) => [`<h1>${title}</h1>`, ...blocks];

const docsOf = (now: Date): Doc[] => {
  const ago = (days: number, hour = 11, minute = 20) =>
    dayOf(now, -days, hour, minute).toISOString();
  const doc = (one: Omit<Doc, "attached" | "design"> & { attached?: Held[] }): Doc => ({
    design: null,
    attached: [],
    ...one,
  });
  return [
    doc({
      id: "d1",
      title: "Reforma del baño",
      folder: "f-casa",
      edited: ago(0),
      pieces: page(
        "Reforma del baño",
        "<p>Dos cotizaciones para cambiar la cerámica y la ducha. Hay que decidir antes del viernes para que el maestro alcance a empezar en enero.</p>",
        '<p><img src="attachments/muro-de-la-ducha.jpg" alt="Muro de la ducha" loading="lazy"></p>',
        "<h2>Comparación</h2>",
        '<div class="table"><table><thead><tr><th>Opción</th><th>Incluye</th></tr></thead><tbody><tr><td>Cerámica Sur</td><td>Material y mano de obra</td></tr><tr><td>Maestro Pedro</td><td>Solo mano de obra</td></tr></tbody></table></div>',
        "<h2>Presupuesto</h2>",
        '<div class="table"><table><thead><tr><th>Partida</th><th>Material</th><th>Unidad</th><th>Cantidad</th><th>Precio</th><th>Total</th><th>Nota</th></tr></thead><tbody><tr><td>Cerámica muro</td><td>Porcelanato 30×60</td><td>m²</td><td>14</td><td>[MONTO]</td><td>[MONTO]</td><td>Color arena</td></tr></tbody></table></div>',
        "<pre><code>medidas: muro 2,40 × 2,10 · ducha 0,90 × 0,90 · desnivel 2 cm hacia el desagüe central</code></pre>",
        '<p>Catálogo en <a href="https://example.com/ceramica">la tienda</a>.</p>',
        "<h2>Pendiente</h2>",
        '<ul class="contains-task-list"><li class="task-list-item"><input type="checkbox" checked disabled> Medir el muro de la ducha</li><li class="task-list-item"><input type="checkbox" disabled> Elegir la cerámica</li></ul>',
      ),
      attached: [
        {
          reference: "attachments/cotizacion-ceramica-sur.pdf",
          name: "Cotización Cerámica Sur.pdf",
          bytes: 420_000,
          here: true,
          in: "d1",
        },
        {
          reference: "attachments/muro-de-la-ducha.jpg",
          name: "Muro de la ducha.jpg",
          bytes: 2_400_000,
          here: false,
          in: "d1",
        },
      ],
    }),
    doc({
      id: "d2",
      title: "Recetas de la abuela",
      folder: "f-personal",
      edited: ago(3),
      pieces: page("Recetas de la abuela", "<p>Pan amasado, sopaipillas y kuchen de manzana.</p>"),
    }),
    doc({
      id: "d3",
      title: "Notas de la reunión del lunes",
      folder: "f-trabajo",
      edited: ago(7),
      pieces: page("Notas de la reunión del lunes", "<p>Revisar el avance del trimestre.</p>"),
      attached: [
        {
          reference: "attachments/minuta.pdf",
          name: "Minuta.pdf",
          bytes: 96_000,
          here: false,
          in: "d3",
        },
      ],
    }),
    doc({
      id: "d4",
      title: "Seguro del auto: coberturas",
      folder: "f-tramites",
      edited: ago(14),
      pieces: page("Seguro del auto: coberturas", "<p>Daños a terceros y robo.</p>"),
    }),
    doc({
      id: "d5",
      title: "Viaje al sur en febrero",
      folder: "f-personal",
      edited: ago(21),
      pieces: page("Viaje al sur en febrero", "<p>Puerto Varas, Frutillar y Chiloé.</p>"),
    }),
  ];
};

export const simulate = (options: Options = {}): Simulation => {
  const now = options.now ?? (() => new Date());
  const pace = options.pace ?? 180;
  const tasks = new Map(tasksOf(now()).map((one) => [one.id, one]));
  const docs = new Map(docsOf(now()).map((one) => [one.id, one]));
  let offline = options.offline ?? false;
  let joined = options.joined ?? true;
  let waiting = 0;
  let syncedAt: string | null = joined
    ? new Date(now().getTime() - 25 * 60_000).toISOString()
    : null;

  const later = <T>(value: T, after = pace): Promise<T> =>
    new Promise((done) => setTimeout(() => done(value), after));
  const refused = (code: string, name?: string) => Promise.reject({ code, name });

  const dayAt = (one: Task): number | null => (one.date ? midnight(civilOf(one.date)) : null);

  const photo = (view: ArgsOf<"phone_photo">["view"]): Photo => {
    const today = midnight(now());
    const open = [...tasks.values()].filter((one) => view.archive || one.status === "open");
    const fits = (one: Task) => {
      if (view.list && one.list !== view.list) return false;
      const on = dayAt(one);
      if (view.window === "today") return on === null || on <= today;
      if (view.window === "upcoming") return on !== null && on > today;
      return true;
    };
    const chosen = open.filter(fits).sort((a, b) => (dayAt(a) ?? today) - (dayAt(b) ?? today));
    const standings: Record<string, Urgency> = {};
    for (const one of chosen) {
      const on = dayAt(one);
      standings[one.id] =
        on === null ? "today" : on < today ? "late" : on === today ? "today" : "ahead";
    }
    return { tasks: chosen, total: chosen.length, lists: LISTS, standings };
  };

  const known = (id: string): Task => {
    const one = tasks.get(id);
    if (!one) throw { code: "notATaskId" };
    return one;
  };

  const written = (one: Task): Task => {
    tasks.set(one.id, one);
    waiting += 1;
    return one;
  };

  const standing = (): Standing => ({
    cloud: joined ? "mario@dav.example" : null,
    device: "Pixel 8",
    synced_at: syncedAt,
    tasks: tasks.size,
    docs: docs.size,
  });

  const paper = (one: Doc): Paper => ({
    id: one.id,
    title: one.title,
    folder: one.folder,
    edited: one.edited,
  });

  const shown = ({ in: _in, ...one }: Held): Attached => one;

  const bring = async ({ reference }: ArgsOf<"phone_bring">): Promise<Attached> => {
    const holder = [...docs.values()].find((one) =>
      one.attached.some((held) => held.reference === reference),
    );
    const held = holder?.attached.find((one) => one.reference === reference);
    if (!holder || !held) return refused("cannotRead", reference);
    if (held.here) return shown(held);
    if (offline) return refused("cloudNotNow");
    for (let step = 1; step <= 4; step += 1) {
      await later(null, pace);
      told({ reference, got: Math.round(((held.bytes ?? 0) * step) / 4), of: held.bytes });
    }
    const kept = { ...held, here: true };
    docs.set(holder.id, {
      ...holder,
      attached: holder.attached.map((one) => (one.reference === reference ? kept : one)),
    });
    return shown(kept);
  };

  const picture = async ({ reference }: ArgsOf<"phone_picture">): Promise<ArrayBuffer> => {
    const held = [...docs.values()]
      .flatMap((one) => one.attached)
      .find((one) => one.reference === reference);
    if (!held?.here) return refused("heldAway", reference);
    return Uint8Array.from(atob(SAMPLE), (one) => one.charCodeAt(0)).buffer;
  };

  const round = async () => {
    if (options.needs) return refused("syncNeeds", options.needs);
    if (offline) return refused("cloudNotNow");
    await later(null, pace * 3);
    const carried = waiting > 0 ? "sent" : "same";
    waiting = 0;
    syncedAt = now().toISOString();
    return { carried, refused: null, deferred: null };
  };

  let asked = 0;

  const answers: { [N in Name]: (args: ArgsOf<N>) => AnswerOf<N> | Promise<AnswerOf<N>> } = {
    phone_standing: () => standing(),
    phone_photo: ({ view }) => photo(view),
    phone_task: ({ id }) => known(id),
    phone_complete: ({ id }) =>
      written({ ...known(id), status: "done", completed_at: now().toISOString() }),
    phone_reopen: ({ id }) => written({ ...known(id), status: "open", completed_at: undefined }),
    phone_step: ({ id, step, done }) => {
      const one = known(id);
      return written({
        ...one,
        steps: one.steps?.map((each) => (each.id === step ? { ...each, done } : each)),
      });
    },
    phone_papers: () => ({ folders: FOLDERS, docs: [...docs.values()].map(paper) }),
    phone_doc: ({ id }) => {
      const one = docs.get(id);
      if (!one) throw { code: "noSuchDoc", name: id };
      const { attached, folder, ...rest } = one;
      const place = FOLDERS.find((each) => each.id === folder)?.name ?? null;
      return { ...rest, place, attachments: attached.map(shown) };
    },
    phone_bring: bring,
    phone_picture: picture,
    phone_open: () => null,
    phone_round: round,
    phone_scan: ({ said }) => {
      if (!said.startsWith("TISTYJOIN1.")) throw { code: "joinUnreadable" };
      const until = now().getTime() + 300_000;
      const provider = providerOf(said);
      if (provider === "webdav")
        return {
          provider,
          email: "mario@dav.example",
          until,
          offered: true,
          ready: true,
          name: "Phone 7f3a",
        };
      return {
        provider,
        email: "mario@example.com",
        until,
        offered: true,
        ready: true,
        name: "Phone 7f3a",
      };
    },
    phone_join_signed: () => {
      if (offline) throw { code: "cloudNotNow" };
      asked = 0;
      return later(null);
    },
    phone_join: ({ password }) => {
      if (offline) throw { code: "cloudNotNow" };
      if (!password) throw { code: "joinWrongPassword" };
      asked = 0;
      return later(null);
    },
    phone_joined: async () => {
      asked += 1;
      await later(null);
      if (asked < 3) return false;
      joined = true;
      return true;
    },
    phone_join_cancel: () => {
      asked = 0;
      return null;
    },
    reminders_book: () => [...tasks.values()].filter((one) => one.status === "open").length,
    reminders_standing: () => ({ notifications: "granted", shows: true, exact: true }),
    reminders_ask: () => ({ notifications: "granted", shows: true, exact: true }),
    reminders_opened: () => null,
    [SCAN_ASK]: () => ({ camera: "granted" }),
    [SCAN]: () => later({ content: "TISTYJOIN1.simulated" }, pace * 4),
    [SCAN_CANCEL]: () => null,
  };

  const bridge: Bridge = async (name, args) => {
    const answer = answers[name] as (one: typeof args) => unknown;
    return (await answer(args)) as AnswerOf<typeof name>;
  };

  return {
    bridge,
    offline(on) {
      offline = on;
    },
    tasks,
    waiting: () => waiting,
  };
};

const fromAddress = (): Options => {
  const asked = new URLSearchParams(typeof location === "undefined" ? "" : location.search);
  return {
    offline: asked.has("offline"),
    joined: asked.get("joined") !== "0",
    needs: asked.get("needs"),
  };
};

// The code's first field names the cloud, as on the computer; anything unreadable stays WebDAV.
const providerOf = (said: string): string => {
  const field = said.slice("TISTYJOIN1.".length).split(".")[0] ?? "";
  try {
    const named = atob(field.replace(/-/g, "+").replace(/_/g, "/"));
    return ["google", "onedrive"].includes(named) ? named : "webdav";
  } catch {
    return "webdav";
  }
};

export const simulated = (): Bridge => {
  const one = simulate(fromAddress());
  if (typeof window !== "undefined") {
    window.addEventListener("tisty-offline", (event) =>
      one.offline(Boolean((event as CustomEvent<boolean>).detail)),
    );
  }
  return one.bridge;
};
