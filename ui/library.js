'use strict'

// Store metadata only, independently from the project files and queue.
const historyKey = 'wmstudio-recent-v1'
const projectId = (path) => path.replaceAll('/', '\\').toLowerCase()
function readRecent() {
  try {
    const parsed = JSON.parse(localStorage.getItem(historyKey))
    if (Array.isArray(parsed))
      return parsed.filter((p) =>
        typeof p?.path === 'string' && /\.wmstudio$/i.test(p.path) &&
        Number.isSafeInteger(p.count) && p.count >= 0 &&
        Number.isFinite(new Date(p.time).getTime()) && typeof p.pinned === 'boolean',
      ).slice(0, 30)
  } catch {}
  return []
}
function storeRecent(items) {
  try {
    localStorage.setItem(historyKey, JSON.stringify(items))
  } catch {
    toast(t('无法更新最近工程记录', 'Could not update recent projects'))
  }
}
function rememberProject() {
  if (!doc.project) return
  const id = projectId(doc.project)
  const items = readRecent()
  const pinned = items.find((p) => projectId(p.path) === id)?.pinned || false
  const others = items.filter((p) => projectId(p.path) !== id)
  if (others.length >= 30) {
    const index = others.findLastIndex((p) => !p.pinned)
    if (index < 0) return
    others.splice(index, 1)
  }
  storeRecent([{ path: doc.project, count: doc.layers.length, time: Date.now(), pinned }, ...others])
}

function renderLibrary() {
  const items = readRecent()
  const query = $('findProject').value.toLowerCase().trim()
  const list = $('recentList')
  list.replaceChildren()
  const matches = items.filter((p) => p.path.toLowerCase().includes(query))
  $('libraryCount').textContent = matches.length + ' / ' + items.length
  $('clearRecent').disabled = !items.some((p) => !p.pinned)
  if (!matches.length) {
    const empty = document.createElement('div')
    empty.className = 'libraryEmpty'
    empty.textContent = items.length
      ? t('没有匹配的工程', 'No matching projects')
      : t('打开或保存工程后，记录会显示在这里。', 'Open or save a project to see it here.')
    list.append(empty)
  }
  for (const pinned of [true, false]) {
    const group = matches.filter((p) => p.pinned === pinned)
    if (!group.length) continue
    const section = document.createElement('h2')
    section.textContent = pinned ? t('已置顶', 'Pinned') : t('最近使用', 'Recently used')
    list.append(section)
    for (const p of group) {
      const row = document.createElement('div')
      row.className = 'row recentRow'
      const open = document.createElement('button')
      open.className = 'recentOpen bare'
      open.innerHTML = icon('project') + '<div><strong></strong><span></span></div><small></small>'
      open.title = p.path
      open.querySelector('strong').textContent = nameOf(p.path)
      open.querySelector('span').textContent = p.path
      const date = new Date(p.time).toLocaleDateString(en() ? 'en-US' : 'zh-CN')
      open.querySelector('small').textContent =
        date + '\n' + p.count + t(' 个选区', p.count === 1 ? ' selection' : ' selections')
      open.onclick = () => {
        $('library').close()
        run(() => openVideo(p.path))
      }
      row.append(open)
      for (const pin of [true, false]) {
        const b = document.createElement('button')
        b.className = 'square bare' + (pin && pinned ? ' pinned' : '')
        b.innerHTML = icon(pin ? 'pin' : 'x')
        b.title = pin ? (pinned ? t('取消置顶', 'Unpin') : t('置顶', 'Pin')) : t('移除记录', 'Remove entry')
        b.setAttribute('aria-label', b.title + ' · ' + nameOf(p.path))
        if (pin) b.setAttribute('aria-pressed', pinned)
        b.onclick = () => {
          const current = readRecent()
          const index = current.findIndex((entry) => entry.path === p.path)
          if (index >= 0) {
            if (pin) current[index].pinned = !pinned
            else current.splice(index, 1)
            storeRecent(current)
          }
          renderLibrary()
        }
        row.append(b)
      }
      list.append(row)
    }
  }
}
async function showLibrary() {
  if (projectBusy || opening || exporting || batchPage || trackingActive) return
  if (playing) await stop()
  $('findProject').value = ''
  $('findProject').placeholder = t('搜索工程名或路径', 'Search by project name or path')
  $('findProject').setAttribute('aria-label', $('findProject').placeholder)
  renderLibrary()
  $('library').showModal()
  $('findProject').focus()
}
function initLibrary() {
  click('recentProjects', showLibrary)
  click('closeLibrary', () => $('library').close())
  click('browseProject', () => {
    $('library').close()
    return pickProject()
  })
  click('clearRecent', () => {
    storeRecent(readRecent().filter((p) => p.pinned))
    renderLibrary()
  })
  $('findProject').oninput = renderLibrary
  $('findProject').onkeydown = (e) => {
    if (e.key === 'Enter' && !e.isComposing) $('recentList').querySelector('.recentOpen')?.click()
  }
  window.addEventListener('storage', (e) => {
    if (e.key === historyKey && $('library').open) renderLibrary()
  })
}
