const invoke = window.__TAURI__.core.invoke;
const out = document.getElementById("out");
const field = (id) => document.getElementById(id).value;

const runs = {
  scan: () => invoke("phone_scan", { said: field("invite") }),
  join: () => invoke("phone_join", { password: field("password") }),
  signed: () => invoke("phone_join_signed"),
  joined: () => invoke("phone_joined"),
  cancel: () => invoke("phone_join_cancel"),
  link: () => invoke("phone_probe_link"),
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
