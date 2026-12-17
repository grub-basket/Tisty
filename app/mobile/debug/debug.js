const invoke = window.__TAURI__.core.invoke;
const out = document.getElementById("out");
const field = (id) => document.getElementById(id).value;

const runs = {
  connect: () =>
    invoke("phone_connect", { address: field("address"), user: field("user"), password: field("password") }),
  round: () => invoke("phone_round"),
  trust: () => invoke("phone_trust"),
  standing: () => invoke("phone_standing"),
  tasks: () => invoke("phone_tasks"),
  docs: () => invoke("phone_docs"),
  read: () => invoke("phone_read", { id: field("doc") }),
};

for (const button of document.querySelectorAll("button[data-run]")) {
  button.addEventListener("click", async () => {
    out.textContent = "…";
    try {
      out.textContent = JSON.stringify(await runs[button.dataset.run](), null, 2);
    } catch (refused) {
      out.textContent = String(refused);
    }
  });
}
