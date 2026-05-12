const { invoke } = window.__TAURI__.core;
const { save, open } = window.__TAURI__.dialog;
const { listen } = window.__TAURI__.event;

// DOM elements
const dropzone = document.getElementById('dropzone');
const workspace = document.getElementById('workspace');
const fileInput = document.getElementById('file-input');
const btnSelect = document.getElementById('btn-select');
const btnReselect = document.getElementById('btn-reselect');
const btnExport = document.getElementById('btn-export');
const btnExportHtml = document.getElementById('btn-export-html');
const fileNameEl = document.getElementById('file-name');
const preview = document.getElementById('preview');
const formatSelect = document.getElementById('format');
const marginInput = document.getElementById('margin');
const statusEl = document.getElementById('status');
const statusText = document.getElementById('status-text');

let currentHtml = '';
let currentFileName = '';
let currentMdContent = '';

// --- File selection via Tauri dialog ---

btnSelect.addEventListener('click', async (e) => {
  e.stopPropagation();
  await selectFile();
});

dropzone.addEventListener('click', async () => {
  await selectFile();
});

async function selectFile() {
  try {
    const selected = await open({
      multiple: false,
      filters: [
        { name: 'Markdown', extensions: ['md', 'markdown', 'txt'] },
      ],
    });
    if (selected) {
      loadFile(selected);
    }
  } catch (err) {
    showStatus('选择文件失败: ' + err, true);
  }
}

// --- Drag & drop via Tauri event ---

listen('tauri://drag-drop', async (event) => {
  const { paths } = event.payload;
  if (paths && paths.length > 0) {
    loadFile(paths[0]);
  }
});

listen('tauri://drag-enter', () => {
  dropzone.classList.add('drag-over');
});

listen('tauri://drag-leave', () => {
  dropzone.classList.remove('drag-over');
});

// --- Load file ---

async function loadFile(path) {
  try {
    showStatus('正在读取文件...');
    const content = await invoke('read_markdown_file', { path });
    currentMdContent = content;

    currentFileName = path.split(/[/\\]/).pop();
    fileNameEl.textContent = currentFileName;

    showStatus('正在转换...');
    currentHtml = await invoke('convert_md_to_html', { markdown: content });

    // Load HTML into iframe
    const blob = new Blob([currentHtml], { type: 'text/html' });
    preview.src = URL.createObjectURL(blob);

    dropzone.classList.add('hidden');
    workspace.classList.remove('hidden');
    hideStatus();
  } catch (err) {
    showStatus('错误: ' + err, true);
  }
}

// --- Reselect ---

btnReselect.addEventListener('click', () => {
  workspace.classList.add('hidden');
  dropzone.classList.remove('hidden');
  currentHtml = '';
  currentFileName = '';
  currentMdContent = '';
});

// --- Export HTML ---

btnExportHtml.addEventListener('click', async () => {
  if (!currentHtml) return;

  const defaultName = currentFileName.replace(/\.(md|markdown|txt)$/i, '') + '.html';

  try {
    const outputPath = await save({
      defaultPath: defaultName,
      filters: [{ name: 'HTML', extensions: ['html'] }],
    });

    if (!outputPath) return;

    await invoke('write_html_file', { path: outputPath, content: currentHtml });
    showStatus('HTML 已保存: ' + outputPath);
    setTimeout(hideStatus, 3000);
  } catch (err) {
    showStatus('导出失败: ' + err, true);
  }
});

// --- Export PDF ---

btnExport.addEventListener('click', async () => {
  if (!currentHtml) return;

  const defaultName = currentFileName.replace(/\.(md|markdown|txt)$/i, '') + '.pdf';

  try {
    const outputPath = await save({
      defaultPath: defaultName,
      filters: [{ name: 'PDF', extensions: ['pdf'] }],
    });

    if (!outputPath) return;

    showStatus('正在生成 PDF，请稍候...');

    const format = formatSelect.value;
    const margin = parseFloat(marginInput.value) || 20;

    await invoke('export_pdf', {
      html: currentHtml,
      outputPath: outputPath,
      options: { format, margin },
    });

    showStatus('PDF 已保存: ' + outputPath);
    setTimeout(hideStatus, 3000);
  } catch (err) {
    showStatus('导出失败: ' + err, true);
  }
});

// --- Status ---

function showStatus(text, isError = false) {
  statusText.textContent = text;
  statusEl.classList.remove('hidden');
  statusEl.classList.toggle('error', isError);
}

function hideStatus() {
  statusEl.classList.add('hidden');
}
