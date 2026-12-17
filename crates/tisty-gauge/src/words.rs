pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed | 1)
    }

    pub fn draw(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn range(&mut self, low: usize, high: usize) -> usize {
        low + (self.draw() % (high - low + 1) as u64) as usize
    }

    pub fn chance(&mut self, percent: u64) -> bool {
        self.draw() % 100 < percent
    }

    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> &'a T {
        &from[(self.draw() % from.len() as u64) as usize]
    }

    pub fn ulid(&mut self, at_ms: u64) -> ulid::Ulid {
        let random = (u128::from(self.draw()) << 16 | u128::from(self.draw() & 0xFFFF))
            & ((1u128 << 80) - 1);
        ulid::Ulid::from_parts(at_ms, random)
    }
}

const VERBS: &[&str] = &[
    "Revisar",
    "Preparar",
    "Enviar",
    "Llamar a",
    "Ordenar",
    "Cerrar",
    "Medir",
    "Probar",
    "Escribir",
    "Pagar",
    "Comprar",
    "Agendar",
    "Arreglar",
    "Migrar",
    "Documentar",
    "Planear",
    "Cotizar",
    "Leer",
];
const THINGS: &[&str] = &[
    "el informe",
    "la factura",
    "el proveedor",
    "la reunión",
    "el presupuesto",
    "la entrega",
    "el contrato",
    "la propuesta",
    "el servidor",
    "la cocina",
    "el auto",
    "la mudanza",
    "el seguro",
    "la migración",
    "el arnés",
    "la base de datos",
    "el instalador",
    "la ventana",
    "el índice",
];
const TAILS: &[&str] = &[
    "del trimestre",
    "de marzo",
    "con el equipo",
    "antes del viernes",
    "para la versión",
    "pendiente",
    "de la casa",
    "del cliente",
    "de la oficina",
    "en la VM",
    "del módulo nuevo",
    "de prueba",
];
const FILL: &[&str] = &[
    "el",
    "la",
    "de",
    "que",
    "con",
    "para",
    "una",
    "por",
    "sin",
    "más",
    "cada",
    "cuando",
    "donde",
    "tarea",
    "paso",
    "nota",
    "estado",
    "cambio",
    "prueba",
    "archivo",
    "línea",
    "medida",
    "ronda",
    "carpeta",
    "documento",
    "equipo",
    "versión",
    "tiempo",
    "lista",
    "página",
    "registro",
    "rama",
];

pub fn title(rng: &mut Rng, n: usize) -> String {
    format!(
        "{} {} {} {n}",
        rng.pick(VERBS),
        rng.pick(THINGS),
        rng.pick(TAILS)
    )
}

pub fn sentence(rng: &mut Rng) -> String {
    let count = rng.range(6, 16);
    let words: Vec<&str> = (0..count).map(|_| *rng.pick(FILL)).collect();
    let mut first = words[0].chars();
    let head: String = first
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + first.as_str())
        .unwrap_or_default();
    format!("{head} {}.", words[1..].join(" "))
}

pub fn prose(rng: &mut Rng, bytes: usize) -> String {
    let mut out = String::new();
    while out.len() < bytes {
        for _ in 0..rng.range(2, 5) {
            out.push_str(&sentence(rng));
            out.push(' ');
        }
        out.push_str("\n\n");
    }
    out.trim_end().to_string()
}

pub fn agent_note(rng: &mut Rng, bytes: usize) -> String {
    let mut out = format!("**Avance** · {}\n\n", sentence(rng));
    while out.len() < bytes {
        out.push_str(&format!(
            "- `crates/tisty-{}/src/{}.rs:{}`: {}\n",
            rng.pick(&["core", "sync", "session"]),
            rng.pick(FILL),
            rng.range(10, 900),
            sentence(rng)
        ));
        if rng.chance(30) {
            out.push_str(&format!(
                "\n```\ncargo test -p tisty-core {}\n```\n\n",
                rng.pick(FILL)
            ));
        }
    }
    out
}

pub fn page(rng: &mut Rng, title: &str, bytes: usize) -> String {
    let mut out = format!("# {title}\n\n");
    let mut section = 1;
    while out.len() < bytes {
        out.push_str(&format!("## Parte {section}\n\n{}\n\n", prose(rng, 600)));
        for _ in 0..rng.range(2, 5) {
            out.push_str(&format!("- {}\n", sentence(rng)));
        }
        out.push('\n');
        section += 1;
    }
    out
}
