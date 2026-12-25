/* Редактор макетов «Афиши»: текст, картинки, удаление, тема, журнал и автосохранение в папку проекта */
(() => {
  if (new URLSearchParams(location.search).has('noeditor')) return;
  function pageRelPath() {
    let p = decodeURIComponent(location.pathname);
    const marker = '/design/';
    const idx = p.lastIndexOf(marker);
    if (idx >= 0) return p.slice(idx + marker.length);
    if (location.protocol.startsWith('http')) return p.replace(/^\/+/, '');
    return p.split('/').pop();
  }
  function sourceHash(s) {
    let h = 2166136261;
    for (let i = 0; i < s.length; i++) {
      h ^= s.charCodeAt(i);
      h = Math.imul(h, 16777619);
    }
    return (h >>> 0).toString(36);
  }
  const PAGE_REL = pageRelPath();
  const SOURCE_SIG = 's2-' + sourceHash(document.body.innerHTML);
  const KEY = 'afisha-edit:' + SOURCE_SIG + ':' + PAGE_REL;
  const SERVER = (location.protocol.startsWith('http') && location.port === '8765') ? location.origin : 'http://127.0.0.1:8765';
  const baseName = (PAGE_REL.split('/').pop() || 'mockup').replace(/\.html?$/i, '');
  const pageLabel = PAGE_REL;

  let store = { html: {}, imgs: {}, log: [], savedLog: 0, deleted: [] };
  try {
    const raw = localStorage.getItem(KEY);
    const loaded = JSON.parse(raw || '{}') || {};
    store = { html: loaded.html || {}, imgs: loaded.imgs || {}, log: loaded.log || [], savedLog: loaded.savedLog || 0, deleted: loaded.deleted || [], theme: loaded.theme };
  } catch (e) {}
  let editMode = false;
  let deleteMode = false;
  let saveTimer = null;
  let remoteTimer = null;
  const lastText = {};
  const lastImg = {};

  const style = document.createElement('style');
  style.textContent = `
    #afisha-editor{position:fixed;right:12px;bottom:calc(84px + env(safe-area-inset-bottom,0px));z-index:9999;display:flex;flex-wrap:wrap;justify-content:flex-end;align-items:center;gap:4px;max-width:320px;padding:5px;border-radius:8px;background:#1C2A39;color:#FBF1DD;font-family:'JetBrains Mono',monospace;font-size:10px;line-height:1;box-shadow:3px 3px 0 #C4614B}
    body.kit-page #afisha-editor{bottom:12px}
    #afisha-editor button, #afisha-editor a{display:inline-flex;align-items:center;min-height:32px;padding:0 8px;border:1px solid rgba(251,241,221,.28);border-radius:4px;background:transparent;color:inherit;font:inherit;letter-spacing:.04em;text-decoration:none;text-transform:uppercase;cursor:pointer}
    #afisha-editor button:hover, #afisha-editor a:hover{background:rgba(251,241,221,.12)}
    #afisha-editor button.is-on{background:#EBB75D;color:#1C2A39;border-color:#EBB75D}
    #afisha-editor .editor-state{display:inline-flex;align-items:center;justify-content:center;width:16px;color:#A79C88;font-size:13px;cursor:default}
    #afisha-editor .editor-state.is-on{color:#EBB75D}
    body.is-editing [contenteditable="true"]{outline:1.5px dashed #EBB75D;outline-offset:2px;min-width:1ch;cursor:text}
    body.is-editing img{cursor:pointer;outline:2px dashed #EBB75D;outline-offset:2px}
    body.is-editing [contenteditable="true"]:focus{outline-style:solid}
    body.is-deleting .phone *, body.is-deleting .kit *, body.is-deleting .kit-header *{cursor:crosshair}
    body.is-deleting .phone *:hover, body.is-deleting .kit *:hover, body.is-deleting .kit-header *:hover{outline:1.5px dashed #CF3F2C;outline-offset:2px}
    #afisha-editor button[data-act="delete"].is-on{background:#CF3F2C;color:#FBF1DD;border-color:#CF3F2C}
  `;
  document.head.appendChild(style);

  const hasTheme = document.body.classList.contains('theme-light') || document.body.classList.contains('theme-dark');
  const toolbar = document.createElement('div');
  toolbar.id = 'afisha-editor';
  toolbar.dataset.editorUi = '';
  const isKitPage = /(^|\/)design-kit\.html$/.test(PAGE_REL) || /design-kit\.html$/.test(location.pathname);
  const kitHref = /\/screens\//.test(location.pathname) ? '../design-kit.html' : 'design-kit.html';
  toolbar.innerHTML = '<span class="editor-state" data-role="autosave" title="Проверяем автосохранение…">●</span>' +
    '<button type="button" data-act="edit">✎ Правка</button>' +
    (hasTheme ? '<button type="button" data-act="theme">Тема</button>' : '') +
    '<button type="button" data-act="delete" title="Нажмите на элемент, чтобы удалить его. Shift+клик удаляет весь блок целиком">Удалить</button>' +
    '<button type="button" data-act="save" title="Сохранить сейчас в папку проекта">Сохранить</button>' +
    '<button type="button" data-act="reset">Сброс</button>' +
    (isKitPage ? '' : `<a href="${kitHref}" title="Открыть дизайн-кит">Дизайн-кит</a>`);
  document.body.appendChild(toolbar);

  function setServerState(on) {
    const dot = toolbar.querySelector('[data-role="autosave"]');
    if (!dot) return;
    dot.classList.toggle('is-on', on);
    dot.title = on ? 'Автосохранение в папку проекта включено' : 'Сервер автосохранения не запущен';
  }
  fetch(SERVER + '/__ping')
    .then((r) => r.ok ? r.json() : Promise.reject(new Error('ping')))
    .then(() => setServerState(true))
    .catch(() => setServerState(false));

  const picker = document.createElement('input');
  picker.type = 'file';
  picker.accept = 'image/*';
  picker.hidden = true;
  picker.dataset.editorUi = '';
  document.body.appendChild(picker);
  let pickTarget = null;

  [...document.querySelectorAll('body *')]
    .filter((el) => !el.closest('#afisha-editor') && !el.matches('script,style'))
    .forEach((el, i) => { el.dataset.delId = String(i); });

  const textSelector = 'h1,h2,h3,p,span,a,button,em,label,li,figcaption,small';
  const editable = [...document.querySelectorAll(textSelector)].filter((el) => {
    if (el.closest('#afisha-editor')) return false;
    if (!el.textContent.trim()) return false;
    if (el.querySelector('img,svg,input,textarea,select,div,section,article,figure,ul,ol')) return false;
    if (el.querySelector(textSelector)) return false;
    return true;
  });
  editable.forEach((el, i) => {
    el.dataset.editId = String(i);
    if (store.html && store.html[i] != null) el.innerHTML = store.html[i];
    lastText[i] = el.innerText.replace(/\s+/g, ' ').trim();
  });

  const images = [...document.querySelectorAll('img')].filter((img) => !img.closest('#afisha-editor'));
  images.forEach((img, i) => {
    img.dataset.editImg = String(i);
    if (store.imgs && store.imgs[i]) img.src = store.imgs[i];
    lastImg[i] = img.getAttribute('src') || '';
  });

  (store.deleted || []).forEach((item) => {
    const id = item && typeof item === 'object' ? item.id : item;
    if (id == null) return;
    const el = document.querySelector('[data-del-id="' + String(id).replace(/"/g, '\\"') + '"]');
    if (el) el.remove();
  });

  if (store.theme && hasTheme) {
    document.body.classList.toggle('theme-dark', store.theme === 'dark');
    document.body.classList.toggle('theme-light', store.theme !== 'dark');
  }

  function describe(el) {
    const cls = typeof el.className === 'string' ? el.className.trim().split(/\s+/).slice(0, 2).join('.') : '';
    return el.tagName.toLowerCase() + (el.id ? '#' + el.id : '') + (cls ? '.' + cls : '');
  }
  function shortSrc(src) {
    if (!src) return '';
    if (src.startsWith('data:')) return 'data:image';
    return src.split('/').pop();
  }
  function clean(s) { return String(s == null ? '' : s).replace(/\s+/g, ' ').trim(); }

  function addLog(entry) {
    store.log.push({ time: new Date().toISOString(), page: pageLabel, ...entry });
    saveNow();
  }

  function saveLocal() {
    const data = {
      html: {},
      imgs: {},
      log: store.log,
      savedLog: store.savedLog || 0,
      deleted: store.deleted || [],
      theme: document.body.classList.contains('theme-dark') ? 'dark' : (document.body.classList.contains('theme-light') ? 'light' : undefined)
    };
    editable.forEach((el, i) => { data.html[i] = el.innerHTML; });
    images.forEach((img, i) => { data.imgs[i] = img.getAttribute('src'); });
    try { localStorage.setItem(KEY, JSON.stringify(data)); } catch (e) { /* file:// или переполнение */ }
  }
  function saveNow() {
    saveLocal();
    clearTimeout(remoteTimer);
    remoteTimer = setTimeout(() => saveRemote(false), 900);
  }
  function saveSoon() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(saveNow, 150);
  }

  function logText(el) {
    const id = el.dataset.editId;
    if (id == null) return;
    const now = clean(el.innerText);
    if (lastText[id] === now) return;
    addLog({ action: 'text', element: describe(el), before: lastText[id], after: now });
    lastText[id] = now;
  }
  function logTextPending() {
    editable.forEach((el) => { clearTimeout(el._logTimer); logText(el); });
  }

  function setEdit(on) {
    editMode = on;
    document.body.classList.toggle('is-editing', on);
    toolbar.querySelector('[data-act="edit"]').classList.toggle('is-on', on);
    editable.forEach((el) => {
      if (on) { el.setAttribute('contenteditable', 'true'); el.spellcheck = false; }
      else el.removeAttribute('contenteditable');
    });
  }
  function setDelete(on) {
    deleteMode = on;
    if (on && editMode) setEdit(false);
    document.body.classList.toggle('is-deleting', on);
    toolbar.querySelector('[data-act="delete"]').classList.toggle('is-on', on);
  }

  const BLOCK_SELECTOR = '.hero-card,.feed-card,.event-card,.mini,.note-card,.poster-card,.leader-card,.playlist-tile,.playlist,.club-card,.block,.shelf,.kit-section,.theme-panel,.state-box,.preset,.list-row,.film-line,.film,.tab,.chip,.seg__btn,.btn,.login,.iconbtn,.brand,.preset-grid,.film-row,.poster-row,.playlists,.mini-grid,.feed-tools,.page-head';
  const FALLBACK_SELECTOR = 'h1,h2,h3,p,span,a,button,em,label,li,figcaption,small,img';
  function deleteTargetFor(el) {
    if (!el) return null;
    return el.closest(BLOCK_SELECTOR) || el.closest(FALLBACK_SELECTOR) || el;
  }
  function deleteElement(el, shiftKey) {
    if (!el) return;
    if (el.closest('#afisha-editor')) return;
    const tag = el.tagName.toLowerCase();
    if (tag === 'body' || tag === 'html' || el.classList.contains('phone') || el.classList.contains('kit') || el.classList.contains('kit-wrap') || el.classList.contains('main')) return;
    const target = shiftKey ? deleteTargetFor(el) : (el.closest(FALLBACK_SELECTOR) || el);
    if (!target || target === document.body || target === document.documentElement) return;
    const delId = target.dataset.delId;
    const snippet = clean(target.innerText || target.getAttribute('src') || target.tagName).slice(0, 160);
    const desc = describe(target);
    target.remove();
    if (delId != null) {
      store.deleted = store.deleted || [];
      store.deleted.push(delId);
    }
    addLog({ action: 'delete', element: desc, before: snippet });
  }

  document.addEventListener('input', (e) => {
    if (!editMode) return;
    const el = e.target.closest && e.target.closest('[contenteditable="true"]');
    if (!el) return;
    saveSoon();
    clearTimeout(el._logTimer);
    el._logTimer = setTimeout(() => logText(el), 700);
  });
  document.addEventListener('focusout', (e) => {
    if (!editMode) return;
    const el = e.target.closest && e.target.closest('[contenteditable="true"]');
    if (!el) return;
    clearTimeout(el._logTimer);
    logText(el);
  });
  document.addEventListener('click', (e) => {
    if (e.target.closest('#afisha-editor')) return;
    if (deleteMode) {
      e.preventDefault();
      e.stopPropagation();
      deleteElement(e.target, e.shiftKey);
      return;
    }
    if (!editMode) return;
    const img = e.target.closest('img');
    if (img) { e.preventDefault(); pickTarget = img; picker.click(); return; }
    if (e.target.closest('a,button')) e.preventDefault();
    const ce = e.target.closest('[contenteditable="true"]');
    if (ce) ce.focus();
  }, true);

  picker.addEventListener('change', () => {
    const file = picker.files && picker.files[0];
    if (!file || !pickTarget) return;
    const img = pickTarget;
    const id = img.dataset.editImg;
    const before = shortSrc(lastImg[id]);
    const reader = new FileReader();
    reader.onload = () => {
      img.src = reader.result;
      lastImg[id] = img.getAttribute('src') || '';
      addLog({ action: 'image', element: describe(img), before, after: file.name });
    };
    reader.readAsDataURL(file);
    picker.value = '';
  });

  function buildCleanHtml() {
    const clone = document.documentElement.cloneNode(true);
    clone.querySelectorAll('#afisha-editor, script, [data-editor-ui]').forEach((el) => el.remove());
    clone.querySelectorAll('[contenteditable]').forEach((el) => el.removeAttribute('contenteditable'));
    clone.querySelectorAll('[data-edit-id],[data-edit-img],[data-del-id]').forEach((el) => {
      el.removeAttribute('data-edit-id');
      el.removeAttribute('data-edit-img');
      el.removeAttribute('data-del-id');
    });
    const body = clone.querySelector('body');
    if (body) body.classList.remove('is-editing', 'is-deleting');
    return '<!doctype html>\n' + clone.outerHTML;
  }

  function formatLogEntry(e) {
    const time = e.time.replace('T', ' ').replace(/\.\d+Z$/, ' UTC');
    let line = `\n## ${time} · ${e.page}\n`;
    if (e.action === 'text') {
      line += `- Текст · ${e.element}\n  - Было: ${clean(e.before)}\n  - Стало: ${clean(e.after)}\n`;
    } else if (e.action === 'image') {
      line += `- Картинка · ${e.element}: ${e.before} → ${e.after}\n`;
    } else if (e.action === 'theme') {
      line += `- Тема: ${e.before} → ${e.after}\n`;
    } else if (e.action === 'delete') {
      line += `- Удалён элемент · ${e.element}: ${clean(e.before)}\n`;
    }
    return line;
  }
  function logTextForFile(entries) {
    return '# Журнал правок макетов «Афиша»\n' + entries.map(formatLogEntry).join('');
  }
  function downloadBlob(name, text) {
    const blob = new Blob([text], { type: name.endsWith('.md') ? 'text/markdown;charset=utf-8' : 'text/html;charset=utf-8' });
    const a = document.createElement('a');
    a.href = URL.createObjectURL(blob);
    a.download = name;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }

  async function saveRemote(manual) {
    const html = buildCleanHtml();
    const newEntries = store.log.slice(store.savedLog || 0);
    const logMarkdown = newEntries.map(formatLogEntry).join('');
    try {
      const res = await fetch(SERVER + '/__save', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ file: PAGE_REL, html, logMarkdown })
      });
      if (!res.ok) throw new Error('HTTP ' + res.status);
      const data = await res.json();
      if (!data.ok) throw new Error(data.error || 'save error');
      if (newEntries.length) {
        store.savedLog = store.log.length;
        saveLocal();
      }
      setServerState(true);
      if (manual) alert('Сохранено в папку проекта: ' + data.html + (data.log ? ' и ' + data.log : ''));
    } catch (e) {
      setServerState(false);
      if (manual) {
        downloadBlob(baseName + '-edited.html', html);
        if (newEntries.length) downloadBlob('edits-log.md', logTextForFile(newEntries));
        alert('Сервер автосохранения не запущен. Запустите python3 design/editor_server.py или используйте скачанные файлы.');
      }
    }
  }

  toolbar.addEventListener('click', (e) => {
    const btn = e.target.closest('button');
    if (!btn) return;
    const act = btn.dataset.act;
    if (act === 'edit') {
      if (!editMode) setDelete(false);
      setEdit(!editMode);
    }
    if (act === 'delete') setDelete(!deleteMode);
    if (act === 'theme') {
      const before = document.body.classList.contains('theme-dark') ? 'dark' : 'light';
      const dark = before === 'dark';
      document.body.classList.toggle('theme-dark', !dark);
      document.body.classList.toggle('theme-light', dark);
      addLog({ action: 'theme', before, after: dark ? 'light' : 'dark' });
    }
    if (act === 'save') {
      clearTimeout(remoteTimer);
      logTextPending();
      saveRemote(true);
    }
    if (act === 'reset') {
      if (confirm('Сбросить все изменения этого макета?')) {
        try { localStorage.removeItem(KEY); } catch (e) {}
        location.reload();
      }
    }
  });
})();
