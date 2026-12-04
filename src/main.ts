import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open, save } from "@tauri-apps/plugin-dialog";
import "./styles.css";

interface MetadataField {
  key: string;
  label: string;
  value: string;
  editable: boolean;
}

interface FileInspection {
  path: string;
  name: string;
  is_pdf: boolean;
  size_bytes: number;
  fields: MetadataField[];
}

interface DragDropPayload {
  paths: string[];
}

let currentFilePath: string | null = null;
let currentFileName = "edited-file";
let currentFields: MetadataField[] = [];
let editingKey: string | null = null;

const dropzoneEl = document.getElementById("dropzone")!;
const pickFileBtn = document.getElementById("pick-file-btn") as HTMLButtonElement;
const saveFileBtn = document.getElementById("save-file-btn") as HTMLButtonElement;
const metadataListEl = document.getElementById("metadata-list")!;
const fileTitleEl = document.getElementById("file-title")!;
const statusMsgEl = document.getElementById("status-msg")!;

function setStatus(msg: string, isError = false) {
  statusMsgEl.textContent = msg;
  statusMsgEl.className = isError ? "status error" : "status";
}

async function loadFile(filePath: string) {
  try {
    setStatus("Inspecting file...");
    const info = await invoke<FileInspection>("inspect_file", { filePath });
    currentFilePath = info.path;
    currentFileName = info.name;
    currentFields = info.fields;
    editingKey = null;
    fileTitleEl.textContent = info.name;
    saveFileBtn.disabled = false;
    renderMetadata();
    setStatus(`Loaded: ${info.name}`);
  } catch (err) {
    setStatus(`Could not inspect file: ${String(err)}`, true);
  }
}

function renderMetadata() {
  if (!currentFields.length) {
    metadataListEl.innerHTML = `<p class="empty-state">No metadata fields found.</p>`;
    return;
  }

  metadataListEl.innerHTML = "";

  for (const field of currentFields) {
    const row = document.createElement("div");
    row.className = `meta-row ${field.editable ? "editable" : "readonly"}`;

    const label = document.createElement("div");
    label.className = "meta-label";
    label.textContent = field.label;
    row.appendChild(label);

    if (field.editable && editingKey === field.key) {
      const input = document.createElement("input");
      input.type = "text";
      input.className = "meta-input";
      input.value = field.value;
      input.setAttribute("aria-label", field.label);

      let committed = false;
      const commitEdit = () => {
        if (committed) return;
        committed = true;
        field.value = input.value.trim();
        editingKey = null;
        renderMetadata();
      };

      input.addEventListener("keydown", (event) => {
        if (event.key === "Enter") commitEdit();
        if (event.key === "Escape") {
          committed = true;
          editingKey = null;
          renderMetadata();
        }
      });
      input.addEventListener("blur", commitEdit);

      row.appendChild(input);
      metadataListEl.appendChild(row);
      input.focus();
      input.select();
      continue;
    }

    const value = document.createElement("div");
    value.className = "meta-value";
    value.textContent = field.value;

    if (field.editable) {
      value.title = "Click to edit";
      value.tabIndex = 0;
      value.setAttribute("role", "button");
      value.setAttribute("aria-label", `Edit ${field.label}`);
      const startEdit = () => {
        editingKey = field.key;
        renderMetadata();
      };
      value.addEventListener("click", startEdit);
      value.addEventListener("keydown", (event) => {
        if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          startEdit();
        }
      });
    }

    row.appendChild(value);
    metadataListEl.appendChild(row);
  }
}

pickFileBtn.addEventListener("click", async () => {
  try {
    const selected = await open({ multiple: false, directory: false });
    if (typeof selected === "string") {
      await loadFile(selected);
    }
  } catch (err) {
    setStatus(`Could not open file picker: ${String(err)}`, true);
  }
});

saveFileBtn.addEventListener("click", async () => {
  if (!currentFilePath) return;

  const createdField = currentFields.find((field) => field.key === "created_utc");
  const modifiedField = currentFields.find((field) => field.key === "modified_utc");
  const accessedField = currentFields.find((field) => field.key === "accessed_utc");
  if (!createdField || !modifiedField || !accessedField) {
    setStatus("The loaded file is missing required timestamp fields.", true);
    return;
  }

  try {
    const destPath = await save({
      defaultPath: `metadits_${currentFileName}`,
    });
    if (!destPath) return;

    saveFileBtn.disabled = true;
    setStatus("Saving file with updated metadata...");
    const result = await invoke<string>("save_file_with_metadata", {
      req: {
        source_path: currentFilePath,
        dest_path: destPath,
        created_utc: createdField.value,
        modified_utc: modifiedField.value,
        accessed_utc: accessedField.value,
      },
    });
    setStatus(result);
    await loadFile(destPath);
  } catch (err) {
    setStatus(`Could not save file: ${String(err)}`, true);
  } finally {
    saveFileBtn.disabled = currentFilePath === null;
  }
});

void listen<DragDropPayload>("tauri://drag-drop", async (event) => {
  dropzoneEl.classList.remove("drag-over");
  const firstPath = event.payload.paths?.[0];
  if (firstPath) {
    await loadFile(firstPath);
  }
}).catch((err) => setStatus(`Could not enable file drop: ${String(err)}`, true));

void listen("tauri://drag-enter", () => {
  dropzoneEl.classList.add("drag-over");
}).catch((err) => setStatus(`Could not enable file drop: ${String(err)}`, true));

void listen("tauri://drag-leave", () => {
  dropzoneEl.classList.remove("drag-over");
}).catch((err) => setStatus(`Could not enable file drop: ${String(err)}`, true));
