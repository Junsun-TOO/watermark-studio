'use strict'

let projectSettings = null,
  projectBusy = false,
  opening = false

function settingsKey(s) {
  return JSON.stringify(s, Object.keys(s).sort())
}
function dirtyProject() {
  return !!doc.modified || (projectSettings !== null && projectSettings !== settingsKey(settings))
}
function projectStatus() {
  const dirty = dirtyProject()
  const name = nameOf(doc.project)
  $('projectTools').hidden = batchPage
  $('projectMenu').title = name || t('工程文件', 'Project files')
  $('projectMenu').classList.toggle('modified', dirty)
  $('saveProject').disabled = $('saveAs').disabled = !v || projectBusy
  $('file').textContent = v
    ? (name ? name + '  ·  ' : '') +
      nameOf(v.path) +
      (dirty ? t('  ·  未保存', '  ·  Unsaved') : '')
    : t('就绪', 'Ready')
  $('file').title = [doc.project, v?.path].filter(Boolean).join('\n')
}
function projectList(show) {
  $('projectList').hidden = !show
  $('projectMenu').setAttribute('aria-expanded', show)
}
async function saveProject(saveAs = false) {
  if (projectBusy || !v || exporting) return false
  projectBusy = true
  try {
    await pendingEdit.catch(() => {})
    await stop()
    await changes
    const saved = await call('saveProject', { en: en(), time, settings, saveAs })
    if (!saved) return false
    doc = saved
    rememberProject()
    projectSettings = settingsKey(settings)
    refresh()
    toast(t('工程已保存', 'Project saved') + ' · ' + nameOf(doc.project))
    return true
  } finally {
    projectBusy = false
    projectStatus()
  }
}
async function mayLeave() {
  await pendingEdit.catch(() => {})
  if (!dirtyProject()) return true
  const dialog = $('unsaved')
  if (dialog.open || projectBusy) return false
  await stop()
  $('unsavedText').textContent = t(
    '尚未保存的选区和轨迹将丢失。工程只记录编辑信息，源视频保持不变。',
    'Unsaved selections and motion paths will be lost. The project links to your source video and stores your edits.',
  )
  const action = await new Promise((resolve) => {
    dialog.returnValue = 'cancel'
    dialog.addEventListener('close', () => resolve(dialog.returnValue), { once: true })
    dialog.showModal()
    $('saveFirst').focus()
  })
  if (action === 'save') return saveProject()
  return action === 'discard'
}
async function pickProject() {
  if (playing) await stop()
  const file = await call('pickProject', { en: en() })
  if (file) await openVideo(file)
}
function initProjects() {
  initLibrary()
  click('projectMenu', () => projectList($('projectList').hidden))
  click('saveProject', () => saveProject())
  click('saveAs', () => saveProject(true))
  click('openProject', pickProject)
  for (const [id, result] of [
    ['discard', 'discard'],
    ['stay', 'cancel'],
    ['saveFirst', 'save'],
  ]) {
    click(id, () => $('unsaved').close(result))
  }
  document.addEventListener('click', (e) => {
    if (!e.target.closest('#projectMenu')) projectList(false)
  })
  document.addEventListener(
    'keydown',
    (e) => {
      if (e.key === 'Escape' && !$('projectList').hidden) {
        projectList(false)
        $('projectMenu').focus()
        e.stopImmediatePropagation()
      }
      if (!e.ctrlKey || document.querySelector('dialog[open]') || batchPage) return
      const key = e.key.toLowerCase()
      if (key === 'p' && e.shiftKey) {
        e.preventDefault()
        e.stopImmediatePropagation()
        projectList(false)
        run(showLibrary)
        return
      }
      if (key === 's' || (key === 'o' && e.shiftKey)) {
        e.preventDefault()
        e.stopImmediatePropagation()
        projectList(false)
        if (e.target.matches('input,select')) e.target.blur()
        run(() => (key === 's' ? saveProject(e.shiftKey) : pickProject()))
      }
    },
    true,
  )
}
