'use strict'
const $ = (id) => document.getElementById(id),
  all = (s, el = document) => [...el.querySelectorAll(s)]
const invoke = window.__TAURI__.core.invoke,
  call = (op, args = {}) => invoke('studio', { op, args })
const defaults = { tint: '#50ddbc', theme: 'dark', language: 'zh' }
let prefs = { ...defaults }
try {
  Object.assign(prefs, JSON.parse(localStorage.getItem('studio-v1') || '{}'))
} catch {}
const en = () => prefs.language === 'en',
  t = (z, e) => (en() ? e : z),
  tr = (s) => t(...s.split('|'))
const esc = (x) =>
  String(x ?? '').replace(
    /[&<>"']/g,
    (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[c],
  )
const nameOf = (p) => (p || '').split(/[\\/]/).pop(),
  clamp = (n, l, h) => Math.max(l, Math.min(h, n)),
  even = (n) => Math.round(n / 2) * 2
const clock = (s) => {
  const m = Math.floor(Math.max(0, s) * 1000)
  return (
    String(Math.floor(m / 60000)).padStart(2, '0') +
    ':' +
    String(Math.floor(m / 1000) % 60).padStart(2, '0') +
    '.' +
    String(m % 1000).padStart(3, '0')
  )
}
const pretty = {
  Auto: 'Auto',
  QuickSync: 'Intel QSV',
  Nvenc: 'NVIDIA NVENC',
  Amf: 'AMD AMF',
  Cpu: 'CPU',
  Avc: 'H.264',
  Hevc: 'H.265',
  Av1: 'AV1',
  Mp4: 'MP4',
  Mkv: 'MKV',
  Mov: 'MOV',
  Webm: 'WebM',
}
const messages = {
  '选区特征不足，请框住清晰边缘并留出少量背景':
    'Select distinct edges and leave a small margin of background.',
  '未能跟上目标，请重新框选或手动添加关键帧':
    'Tracking lost the target. Refine the selection or add manual keys.',
  '请将播放头移到生效时段内，并留出至少两帧':
    'Move inside the active interval and leave at least two frames.',
  '关键帧过多，请分段处理': 'Too many keys. Track a shorter segment.',
  正在跟踪: 'Tracking in progress',
  请切换到平滑移动后再跟踪: 'Choose Linear before tracking.',
  工程文件损坏或格式无效: 'Damaged or invalid project file.',
  '工程文件超过 64 MB，请减少选区或笔画':
    'Project exceeds 64 MB. Use fewer selections or brush strokes.',
  此工程版本不受支持: 'Unsupported project version.',
  无法读取工程: 'Cannot open the project',
  无法保存工程: 'Cannot save the project',
  找不到工程源视频: 'Cannot find the source video.',
  '视频尺寸、帧率或时长与工程不匹配':
    'The size, frame rate or duration does not match the project.',
  '请使用 .wmstudio 工程扩展名': 'Use the .wmstudio project extension.',
  '工程已保存，后续编辑尚未保存': 'Project saved. More recent edits remain unsaved.',
  无效笔画: 'Invalid brush stroke.',
  '选区模板无效，请重新设置': 'Invalid template. Select the area again.',
  '选区数据损坏，请重新绘制': 'Damaged selection data. Redraw the area.',
  无文件名: 'Missing filename.',
  找不到输出目录: 'Cannot find the destination.',
  无法生成唯一输出文件名: 'Unable to find a free output name.',
  队列编号重复: 'Duplicate queue identifier.',
  缓存目录无效: 'Invalid cache directory.',
  没有选区模板: 'No selection template.',
  '处理线程意外结束，请检查视频和选区':
    'The worker stopped unexpectedly. Check the video and selections.',
  '临时文件名冲突，请重试': 'Temporary filename conflict. Please retry.',
  '失败，CPU 重试也失败。': ' failed and the CPU retry also failed. ',
  请先打开视频: 'Open a video first.',
  视频文件不存在: 'Video file not found.',
  文件中没有视频轨: 'This file has no video track.',
  不支持此画面尺寸: 'Unsupported frame size.',
  无法读取视频时长: 'Unable to read video duration.',
  无法识别视频帧率: 'Unable to detect frame rate.',
  无法读取媒体信息: 'Cannot read media information.',
  未能读取这一帧: 'Unable to read this frame.',
  '播放失败，请检查视频文件': 'Playback failed. Check the input file.',
  '请只框选水印，至少留出 20% 的画面作参考':
    'Select only the watermark, leaving at least 20% of the frame visible.',
  '画笔跨度过大，请新建选区后分开绘制': 'Brush area is too large. Paint in separate selections.',
  画笔选区尺寸无效: 'Invalid brush area.',
  时间范围无效: 'The start must precede the end and both must be within the clip.',
  '未识别到固定浅色文字，请缩小选框或切换到区域填补':
    'No fixed light text found. Try a tighter rectangle or Region fill.',
  '未识别到深色文字，请缩小选框或切换到区域填补':
    'No dark text found. Try a tighter rectangle or Region fill.',
  无法获取采样帧: 'Could not sample frames.',
  '多帧采样失败，请检查视频或切换到区域填补':
    'Sampling failed. Check the video or switch to Region fill.',
  没有可添加的视频: 'No new videos to add. Check for duplicates or unsupported formats.',
  正在读取视频: 'Reading video…',
  等待重新开始: 'Ready to restart',
  '已回退到 CPU': 'Switched to CPU',
  队列运行中: 'The queue is running.',
  请先在编辑器绘制水印选区: 'Draw a selection in the editor first.',
  尚无等待中的任务: 'No pending jobs.',
  请选择有效的输出目录: 'Choose a valid destination.',
  输出目录不存在: 'Destination not found.',
  '输出名称无效，请修改命名规则': 'Invalid output name. Change the naming pattern.',
  '名称只支持普通文字、{name} 和 {n}，不能包含路径':
    'Use plain text, {name} and {n}. Paths are not allowed.',
  '文件已存在，请换一个文件名，以免覆盖原文件': 'File already exists. Choose a new name.',
  '输出文件已存在，请换名导出': 'File already exists. Choose a new name.',
  请先在画面上框选水印: 'Select a watermark first.',
  '导出参数不兼容，请检查格式、编码和画质':
    'Incompatible export options. Check format, codec and quality.',
  '未找到 FFmpeg 或 FFprobe，请放在程序旁或加入 PATH':
    'Missing FFmpeg or FFprobe. Place both next to this app or on PATH.',
  处理失败: 'Processing failed.',
  已取消: 'Cancelled',
  处理中: 'Processing',
  正在导出: 'Exporting',
  未能保存队列: 'Could not save queue',
  '本窗口不保存队列。': 'This window cannot save the queue. ',
  另一窗口正在使用本地队列: 'Another window is using the queue.',
  '选区时段不在视频内，请改用按比例适配':
    'The selection is outside the clip. Try proportional timing.',
  '缩放后选区过大，请缩小选区': 'Scaled selection is too large. Make it smaller.',
  '画笔过细，缩放后没有可处理的像素': 'Brush marks are too fine for the scaled video.',
  编码失败: 'Encoding failed',
  解码失败: 'Decoding failed',
  读取失败: 'Read failed',
  目标分辨率过大: 'Output resolution is too large.',
  试编码超时: 'Encoder test timed out.',
  试编码失败: 'Encoder test failed.',
}
function localize(msg) {
  let s = String(msg ?? '')
  if (!en()) return s
  s = s.replace(/区域 (\d+)  /g, 'Selection $1 · ')
  for (const [z, e] of Object.entries(messages)) s = s.replaceAll(z, e)
  return s
}
let toastTimer
function toast(text) {
  clearTimeout(toastTimer)
  const box = $('toast'),
    host = document.querySelector('dialog[open]') || document.body
  host.appendChild(box)
  box.textContent = localize(text)
  box.hidden = false
  toastTimer = setTimeout(() => (box.hidden = true), 4800)
}
function run(f) {
  return Promise.resolve()
    .then(f)
    .catch((e) => {
      if (String(e) !== '已取消') toast(e)
    })
}
const click = (id, fn) => ($(id).onclick = (ev) => run(() => fn(ev)))
function listen(sel, fn) {
  all(sel).forEach((node) => (node.onclick = () => run(() => fn(node))))
}
function choose(sel, key, value) {
  all(sel).forEach((b) => {
    let on = b.dataset[key] === String(value)
    b.classList.toggle('on', on)
    b.setAttribute('aria-pressed', on)
  })
}
function button(id, label, sym = '', disabled = false, cls = '') {
  return `<button data-action="${id}" class="${cls}" ${disabled ? 'disabled' : ''}>${sym ? icon(sym) : ''}${esc(label)}</button>`
}
const palette = ['#50ddbc', '#61a7ff', '#a78bfa', '#f281b4', '#ff9575', '#efc359', '#88cc60']
const system = matchMedia('(prefers-color-scheme: light)')
let dark = true
function appearance() {
  dark = prefs.theme === 'dark' || (prefs.theme === 'auto' && !system.matches)
  const html = document.documentElement,
    c = prefs.tint
  const rgb = c
    .slice(1)
    .match(/../g)
    .map((v) => parseInt(v, 16) / 255)
    .map((v) => (v < 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
  const lightness = rgb[0] * 0.2126 + rgb[1] * 0.7152 + rgb[2] * 0.0722
  html.classList.toggle('light', !dark)
  html.style.setProperty('--contrast', lightness > 0.2 ? '#081312' : '#ffffff')
  html.style.setProperty('--accent', c)
  html.style.setProperty(
    '--ink',
    dark && lightness < 0.32
      ? `color-mix(in srgb,${c} 46%,white)`
      : !dark && lightness > 0.16
        ? `color-mix(in srgb,${c} 48%,black)`
        : c,
  )
  $('hex').value = c.toUpperCase()
  $('tint').value = c
  choose('[data-theme]', 'theme', prefs.theme)
  choose('[data-color]', 'color', c)
  choose('[data-locale]', 'locale', prefs.language)
  localStorage.setItem('studio-v1', JSON.stringify(prefs))
  draw()
}
function language() {
  document.documentElement.lang = en() ? 'en' : 'zh-CN'
  all('[data-i]').forEach((n) => (n.textContent = tr(n.dataset.i)))
  all('[data-hint]').forEach((n) => (n.title = tr(n.dataset.hint)))
  all('[data-tip]').forEach((n) => {
    n.title = tr(n.dataset.tip)
    n.setAttribute('aria-label', n.title)
  })
  all('[data-icon]').forEach((n) => {
    n.querySelector(':scope > .ico')?.remove()
    n.insertAdjacentHTML('afterbegin', icon(n.dataset.icon))
  })
  $('lang').querySelector('span').textContent = en() ? '中文' : 'EN'
  $('seek').ariaLabel = t('时间轴', 'Timeline')
  $('tint').ariaLabel = t('自定义主题色', 'Custom accent color')
  window.__TAURI__.window
    .getCurrentWindow()
    .setTitle(t('净影 · 视频去水印', 'Watermark Studio · Video editor'))
    .catch(() => {})
  appearance()
  refresh()
  if (queue) renderQueue()
  if ($('output').open) singleOptions()
}
function initAppearance() {
  $('swatches').innerHTML = palette
    .map((c) => `<button data-color="${c}" style="--swatch:${c}" title="${c}"></button>`)
    .join('')
  listen('[data-color]', (b) => {
    prefs.tint = b.dataset.color
    appearance()
  })
  listen('[data-theme]', (b) => {
    prefs.theme = b.dataset.theme
    appearance()
  })
  listen('[data-locale]', (b) => {
    prefs.language = b.dataset.locale
    language()
  })
  $('tint').oninput = (e) => {
    prefs.tint = e.target.value
    appearance()
  }
  $('hex').onchange = (e) => {
    const s = e.target.value.trim().replace(/^#/, '')
    if (/^[a-f0-9]{6}$/i.test(s)) prefs.tint = '#' + s.toLowerCase()
    appearance()
  }
  $('hex').onkeydown = (e) => {
    if (e.key === 'Enter') e.target.blur()
  }
  click('resetColor', () => {
    prefs.tint = defaults.tint
    appearance()
  })
  system.onchange = appearance
  click('lang', () => {
    prefs.language = en() ? 'zh' : 'en'
    language()
  })
  click('appearance', () => $('prefs').showModal())
  listen('.close', (b) => b.closest('dialog').close())
  all('dialog').forEach((d) => {
    d.onclose = () => {
      if (!d.contains($('toast'))) return
      $('toast').hidden = true
      document.body.appendChild($('toast'))
    }
  })
}
let doc = { video: null, layers: [], selected: null },
  v = null,
  tool = 'rect',
  view = 'edit',
  time = 0,
  split = 0.5,
  peek = false,
  zoom = 1,
  pan = [0, 0],
  drag = null,
  geo = null
let queue = null,
  batchPage = false,
  editingTemplate = false,
  devices = null,
  settings = null,
  exporting = false
let playing = false,
  seq = 0,
  busy = false,
  before = null,
  after = null,
  mode = 'Light',
  brushMode = 'Fill',
  blockSize = 16,
  pendingEdit = Promise.resolve()
const canvas = $('screen'),
  ctx = canvas.getContext('2d'),
  current = () => doc.layers[doc.selected],
  enabled = () => doc.layers.some((r) => r.enabled)
const statusName = (state) =>
  ({
    Waiting: t('等待中', 'Waiting'),
    Running: t('处理中', 'Running'),
    Complete: t('已完成', 'Complete'),
    Failed: t('失败', 'Failed'),
    Cancelled: t('已取消', 'Cancelled'),
  })[state]
function paintFrame(bytes) {
  if (bytes.byteLength < 8 || !v) return
  const len = v.w * v.h * 3
  if (bytes.byteLength !== 8 + len && bytes.byteLength !== 8 + 2 * len) return
  time = new DataView(bytes).getFloat64(0, true)
  function read(offset, reuse) {
    const c =
      reuse && reuse.width === v.w && reuse.height === v.h ? reuse : new OffscreenCanvas(v.w, v.h)
    const g = c.getContext('2d'),
      im = g.createImageData(v.w, v.h),
      src = new Uint8Array(bytes, offset, len)
    const rgba = new Uint32Array(im.data.buffer)
    for (let i = 0, j = 0; i < rgba.length; i++, j += 3)
      rgba[i] = 0xff000000 | (src[j + 2] << 16) | (src[j + 1] << 8) | src[j]
    g.putImageData(im, 0, 0)
    return c
  }
  before = read(8, before)
  after = bytes.byteLength === 8 + 2 * len ? read(8 + len, after) : null
  timeline()
  draw()
}
function timeline() {
  $('clock').textContent = clock(time)
  $('duration').textContent = clock(v?.duration || 0)
  $('seek').max = v?.duration || 1
  $('seek').value = time
  $('seek').style.setProperty('--progress', (time / (v?.duration || 1)) * 100 + '%')
  const r = current()
  updateMotion()
  $('range').hidden = !r
  if (r) {
    $('range').style.left = (r.start / v.duration) * 100 + '%'
    $('range').style.width = ((r.end - r.start) / v.duration) * 100 + '%'
  }
}
function waiting(flag, label) {
  busy = flag
  $('busy').hidden = !flag
  $('busy').querySelector('span').textContent = label || t('正在分析选区…', 'Analyzing selections…')
}
function stop() {
  clearTimeout(seekTimer)
  seq++
  playing = false
  waiting(false)
  $('play').innerHTML = icon('play')
  return call('stop')
}
async function seek(pos = time, play = false) {
  if (!v) return
  clearTimeout(seekTimer)
  const token = ++seq
  playing = play
  $('play').innerHTML = icon(play ? 'pause' : 'play')
  const fixed = view !== 'edit' && enabled()
  const timer = setTimeout(() => {
    if (seq === token) waiting(true, fixed ? undefined : t('读取画面…', 'Reading frame…'))
  }, 220)
  try {
    const frameTime = Math.round(pos * v.fps) / v.fps
    const bytes = await invoke('frame', { time: clamp(frameTime, 0, v.duration), fixed, play })
    if (token !== seq) return
    waiting(false)
    clearTimeout(timer)
    if (!play) {
      paintFrame(bytes)
      return
    }
    while (seq === token && playing) {
      const buf = await invoke('next_frame')
      if (token !== seq) return
      if (!buf.byteLength) break
      if (buf.byteLength > 1) paintFrame(buf)
      await new Promise(requestAnimationFrame)
    }
  } catch (e) {
    if (token !== seq) return
    view = 'edit'
    refresh()
    throw e
  } finally {
    clearTimeout(timer)
    if (token === seq) {
      waiting(false)
      playing = false
      $('play').innerHTML = icon('play')
    }
  }
}
async function switchView(next) {
  if (next !== 'edit' && !enabled()) return
  view = next
  refresh()
  if (v) await seek()
}
async function openVideo(path, template = false) {
  if (!path || exporting || queue?.started || opening || projectBusy || trackingActive) return
  await stop()
  if (template && v?.path === path && enabled()) {
    editingTemplate = true
    showPage(false)
    return
  }
  opening = true
  try {
    if (!(await mayLeave())) return
    clearTimeout(seekTimer)
    waiting(true, t('正在打开视频…', 'Opening video…'))
    const data = await call('open', { path, template, en: en() })
    if (!data) return
    clearTimeout(toastTimer)
    $('toast').hidden = true
    if (data.folder) {
      await enterBatch(false)
      return addPaths([path])
    }
    doc = data
    v = doc.video
    editingTemplate = template && !doc.project
    projectSettings = data.settings ? settingsKey(data.settings) : null
    if (data.settings) settings = data.settings
    tool = 'rect'
    time = data.time || 0
    view = 'edit'
    mode = 'Light'
    brushMode = 'Fill'
    blockSize = 16
    zoom = 1
    pan = [0, 0]
    split = 0.5
    before = after = null
    drag = null
    showPage(false)
    refresh()
    await seek()
    rememberProject()
    if (data.relinked)
      toast(
        t(
          '已重新定位源视频，请保存工程以更新路径。',
          'Source relinked. Save the project to update its path.',
        ),
      )
  } finally {
    opening = false
    waiting(false)
  }
}
function edit(kind, args = {}) {
  const at = time
  const change = async () => {
    if (trackingActive || !v) return
    await stop()
    const previewMethod = kind === 'update' && (args.mode || args.block) && view !== 'edit'
    const updated = await call('edit', { kind, time: at, ...args })
    if (updated.revision !== doc.revision) after = null
    doc = updated
    if (!previewMethod) view = 'edit'
    refresh()
    if (previewMethod) await seek(at)
  }
  pendingEdit = pendingEdit.then(change, change)
  return pendingEdit
}
function setTool(next) {
  if (playing) run(stop)
  if (next === 'erase' && !current()) return
  tool = next
  view = 'edit'
  refresh()
}

function draw() {
  if (!v || !before || canvas.hidden || batchPage) return
  const dpr = window.devicePixelRatio,
    W = canvas.clientWidth,
    H = canvas.clientHeight
  if (!W || !H) return
  if (canvas.width !== Math.round(W * dpr) || canvas.height !== Math.round(H * dpr)) {
    canvas.width = Math.round(W * dpr)
    canvas.height = Math.round(H * dpr)
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0)
  ctx.clearRect(0, 0, W, H)
  const accent = prefs.tint,
    side = view === 'side' && !peek && after,
    ww = side ? (W - 8) / 2 : W
  const k = Math.min(ww / v.w, H / v.h) * zoom,
    w = k * v.w,
    h = k * v.h,
    maxX = Math.max(0, (w - ww) / 2),
    maxY = Math.max(0, (h - H) / 2),
    x = (ww - w) / 2 + clamp(pan[0], -maxX, maxX),
    y = (H - h) / 2 + clamp(pan[1], -maxY, maxY)
  geo = { k, x, y, w, h, ww, H }
  $('zoomLevel').textContent = Math.round(zoom * 100) + '%'
  $('zoomOut').disabled = zoom <= 1
  $('zoomIn').disabled = zoom >= 8
  function image(c, offset = 0) {
    ctx.drawImage(c, x + offset, y, w, h)
  }
  function badge(text, X) {
    ctx.font = '12px "Segoe UI","Microsoft YaHei UI"'
    ctx.fillStyle = '#090d17c9'
    ctx.beginPath()
    ctx.roundRect(X, 12, ctx.measureText(text).width + 20, 25, 6)
    ctx.fill()
    ctx.fillStyle = '#fff'
    ctx.fillText(text, X + 10, 29)
  }
  if (peek || !after || view === 'edit') image(before)
  else if (side) {
    ctx.save()
    ctx.beginPath()
    ctx.rect(0, 0, ww, H)
    ctx.clip()
    image(before)
    ctx.restore()
    ctx.save()
    ctx.beginPath()
    ctx.rect(ww + 8, 0, ww, H)
    ctx.clip()
    image(after, ww + 8)
    ctx.restore()
    badge(t('原画', 'Original'), 12)
    badge(t('修复', 'Repaired'), ww + 20)
  } else if (view === 'wipe') {
    const X = x + w * split
    image(before)
    ctx.save()
    ctx.beginPath()
    ctx.rect(X, 0, W, H)
    ctx.clip()
    image(after)
    ctx.restore()
    ctx.fillStyle = 'white'
    ctx.fillRect(X - 1, y, 2, h)
    ctx.beginPath()
    ctx.arc(X, H / 2, 15, 0, 7)
    ctx.fill()
    ctx.fillStyle = '#101419'
    ctx.font = 'bold 15px sans-serif'
    ctx.fillText('↔', X - 8, H / 2 + 5)
    badge(t('原画', 'Original'), 12)
    badge(t('修复', 'Repaired'), W - 86)
  } else image(after)
  if (peek || view !== 'edit') return
  ctx.save()
  ctx.beginPath()
  ctx.rect(x, y, w, h)
  ctx.clip()
  function box(a, color, selected, r) {
    const X = x + a.x * k,
      Y = y + a.y * k,
      A = a.w * k,
      B = a.h * k
    ctx.strokeStyle = color
    ctx.lineWidth = selected ? 2 : 1.3
    ctx.fillStyle = color + '24'
    if (r?.mask) {
      if (!r.cache || r.color !== accent) {
        const mask = new OffscreenCanvas(r.area.w, r.area.h),
          g = mask.getContext('2d'),
          im = g.createImageData(mask.width, mask.height)
        const rgb = parseInt(accent.slice(1), 16)
        for (let i = 0; i < r.mask.length; i++)
          if (r.mask[i]) im.data.set([rgb >> 16, (rgb >> 8) & 255, rgb & 255, 114], i * 4)
        g.putImageData(im, 0, 0)
        r.cache = mask
        r.color = accent
      }
      ctx.drawImage(r.cache, X, Y, A, B)
    } else ctx.fillRect(X, Y, A, B)
    ctx.strokeRect(X, Y, A, B)
    if (selected) {
      ctx.fillStyle = '#fff'
      ctx.lineWidth = 1.4
      for (let i = 0; i <= 2; i++)
        for (let j = 0; j <= 2; j++)
          if (i !== 1 || j !== 1) {
            ctx.fillRect(X + (A * i) / 2 - 3.5, Y + (B * j) / 2 - 3.5, 7, 7)
            ctx.strokeRect(X + (A * i) / 2 - 3.5, Y + (B * j) / 2 - 3.5, 7, 7)
          }
    }
  }
  drawPath(current(), x, y, k)
  doc.layers.forEach((r, i) => {
    if (r.enabled)
      box(
        drag?.index === i && drag.area ? drag.area : areaAt(r),
        time >= r.start && time < r.end ? accent : '#ffac63',
        i === doc.selected,
        r,
      )
  })
  if (drag?.kind === 'rect' && drag.area) box(drag.area, accent, false)
  if (drag?.points) {
    ctx.lineCap = 'round'
    ctx.lineJoin = 'round'
    ctx.lineWidth = +$('radius').value * 2 * k
    ctx.strokeStyle = (tool === 'erase' ? '#fe846f' : accent) + 'a1'
    ctx.beginPath()
    drag.points.forEach(([a, b]) => ctx.lineTo(x + a * k, y + b * k))
    ctx.stroke()
  }
  ctx.restore()
}
function point(ev) {
  const b = canvas.getBoundingClientRect()
  return [
    Math.round((ev.clientX - b.left - geo.x) / geo.k),
    Math.round((ev.clientY - b.top - geo.y) / geo.k),
  ]
}
function hit(X, Y) {
  const a = areaAt(current())
  if (a && current().enabled) {
    for (let i = -1; i <= 1; i++)
      for (let j = -1; j <= 1; j++)
        if (
          (i || j) &&
          Math.hypot(X - a.x - (a.w * (i + 1)) / 2, Y - a.y - (a.h * (j + 1)) / 2) * geo.k < 8
        )
          return { kind: 'resize', index: doc.selected, i, j, origin: a }
  }
  for (let i = doc.layers.length - 1; i >= 0; i--) {
    const r = doc.layers[i],
      b = areaAt(r)
    if (r.enabled && X >= b.x && Y >= b.y && X <= b.x + b.w && Y <= b.y + b.h)
      return { kind: 'move', index: i, origin: b }
  }
  return null
}
canvas.onpointerdown = (e) => {
  if (!v || !geo || busy || peek) return
  if ((e.button === 1 || (e.button === 0 && e.shiftKey)) && zoom > 1) {
    e.preventDefault()
    drag = { kind: 'pan', x: e.clientX, y: e.clientY, offset: [...pan] }
    if (e.isTrusted) canvas.setPointerCapture(e.pointerId)
    canvas.style.cursor = 'grabbing'
    return
  }
  if (e.button !== 0) return
  if (playing) run(stop)
  const [X, Y] = point(e)
  if (view === 'wipe') {
    drag = { kind: 'wipe' }
    if (e.isTrusted) canvas.setPointerCapture(e.pointerId)
    slide(X)
    return
  }
  if (view !== 'edit' || X < 0 || Y < 0 || X > v.w || Y > v.h) return
  if (e.isTrusted) canvas.setPointerCapture(e.pointerId)
  if (tool !== 'rect') drag = { kind: 'stroke', points: [[X, Y]] }
  else {
    const target = hit(X, Y)
    drag = { ...(target || { kind: 'rect' }), X, Y }
    if (target) doc.selected = target.index
  }
  draw()
}
function slide(X) {
  split = clamp(X / v.w, 0.02, 0.98)
  draw()
}
canvas.onpointermove = (e) => {
  if (!geo || !v) return
  let [X, Y] = point(e)
  X = clamp(X, 0, v.w)
  Y = clamp(Y, 0, v.h)
  if (!drag) {
    const h = hit(X, Y)
    canvas.style.cursor =
      view === 'wipe'
        ? 'ew-resize'
        : view !== 'edit'
          ? 'default'
          : tool !== 'rect' || !h
            ? 'crosshair'
            : h.kind === 'move'
              ? 'move'
              : !h.i
                ? 'ns-resize'
                : !h.j
                  ? 'ew-resize'
                  : h.i === h.j
                    ? 'nwse-resize'
                    : 'nesw-resize'
    return
  }
  if (drag.kind === 'pan') {
    pan = boundPan(drag.offset[0] + e.clientX - drag.x, drag.offset[1] + e.clientY - drag.y)
    draw()
    return
  }
  if (drag.kind === 'wipe') {
    slide(X)
    return
  }
  if (drag.points) {
    drag.points.push([X, Y])
    draw()
    return
  }
  const a = drag.origin
  if (!a) {
    const x = even(Math.min(drag.X, X)),
      y = even(Math.min(drag.Y, Y))
    drag.area = { x, y, w: even(Math.max(drag.X, X)) - x, h: even(Math.max(drag.Y, Y)) - y }
  } else if (drag.kind === 'move') {
    drag.area = {
      ...a,
      x: clamp(a.x + even(X - drag.X), 0, v.w - a.w),
      y: clamp(a.y + even(Y - drag.Y), 0, v.h - a.h),
    }
  } else {
    const x = drag.i < 0 ? clamp(even(X), 0, a.x + a.w - 6) : a.x,
      y = drag.j < 0 ? clamp(even(Y), 0, a.y + a.h - 6) : a.y
    drag.area = {
      x,
      y,
      w: (drag.i > 0 ? clamp(even(X), x + 6, v.w) : a.x + a.w) - x,
      h: (drag.j > 0 ? clamp(even(Y), y + 6, v.h) : a.y + a.h) - y,
    }
  }
  draw()
}
canvas.onpointerup = (e) => {
  if (!drag) return
  if (drag.kind !== 'stroke' && drag.kind !== 'wipe') canvas.onpointermove(e)
  const d = drag
  drag = null
  run(async () => {
    if (d.kind === 'pan') {
      canvas.style.cursor = 'default'
      return
    }
    if (d.kind === 'wipe') return
    if (d.points)
      await edit('stroke', {
        points: d.points,
        mode: brushMode,
        block: blockSize,
        erase: tool === 'erase',
        radius: +$('radius').value,
      })
    else if (d.kind === 'rect') {
      if (d.area?.w >= 6 && d.area?.h >= 6) await edit('rect', { area: d.area, mode, block: blockSize })
      else await edit('select', { index: null })
    } else if (d.area) await edit('transform', { index: d.index, area: d.area })
    else await edit('select', { index: d.index })
  }).finally(refresh)
}
canvas.onpointercancel = () => {
  drag = null
  draw()
}
canvas.ondblclick = () => {
  if (view === 'wipe') {
    split = 0.5
    draw()
  }
}
new ResizeObserver(draw).observe(canvas)
function refresh() {
  const r = current()
  if (tool === 'erase' && !r) tool = 'rect'
  canvas.hidden = !v
  $('empty').hidden = !!v
  $('stage').classList.toggle('loaded', !!v)
  projectStatus()
  $('zoomControls').hidden = !v
  $('meta').textContent = v ? `${v.w} × ${v.h}  ·  ${Number(v.fps.toFixed(2))} fps` : ''
  $('export').disabled = !enabled() || exporting || queue?.started
  $('export').hidden = batchPage
  $('open').hidden = batchPage
  $('undo').disabled = !doc.undo
  $('redo').disabled = !doc.redo
  $('addLayer').disabled = !v
  $('batchTab').querySelector('span').textContent = editingTemplate
    ? t('应用到队列', 'Apply to batch')
    : t('批量处理', 'Batch')
  $('preview').disabled = !enabled()
  $('brushSize').hidden = tool === 'rect'
  $('layersCount').textContent = doc.layers.length
  const methods = Object.fromEntries(all('[data-mode]').map((b) => [b.dataset.mode, b.textContent]))
  $('layers').innerHTML =
    doc.layers
      .map(
        (l, i) =>
          `<div class="layer row ${i === doc.selected ? 'on' : ''}" data-index="${i}"><i>${icon(l.mask ? 'brush' : 'rect')}</i><span>${t('选区', 'Selection')} ${i + 1}</span><small class="layerMethod" title="${methods[l.mode]}">${methods[l.mode]}</small><div class="push"></div>${['eye', 'copy', 'trash'].map((k, j) => `<button class="square bare" data-do="${k}" title="${[l.enabled ? t('停用', 'Disable') : t('启用', 'Enable'), t('复制', 'Duplicate'), t('删除', 'Delete')][j]}">${icon(!l.enabled && j === 0 ? 'hidden' : k)}</button>`).join('')}</div>`,
      )
      .join('') ||
    `<div class="emptyLayers">${icon('rect')}${v ? t('在画面上框选或涂抹水印', 'Draw or paint over a watermark') : t('打开视频后即可添加选区', 'Open a video to add selections')}</div>`
  const chosen = $('layers').querySelector('.on')
  if (chosen) {
    const y = chosen.offsetTop - $('layers').offsetTop
    if (
      y < $('layers').scrollTop ||
      y + chosen.offsetHeight > $('layers').scrollTop + $('layers').clientHeight
    )
      $('layers').scrollTop = y
  }
  all('[data-view]').forEach((b) => (b.disabled = b.dataset.view !== 'edit' && !enabled()))
  all('[data-tool]').forEach((b) => (b.disabled = b.dataset.tool === 'erase' && !r))
  choose('[data-tool]', 'tool', tool)
  choose('[data-view]', 'view', view)
  const method = r?.mode || (tool === 'brush' ? brushMode : mode)
  choose('[data-mode]', 'mode', method)
  $('methodHint').textContent = tr(document.querySelector('.modes .on').dataset.hint)
  $('mosaicSize').hidden = method !== 'Mosaic'
  $('block').value = r?.block ?? blockSize
  $('blockValue').textContent = $('block').value + ' px'
  ;['prev', 'play', 'next', 'fit', 'seek'].forEach((id) => ($(id).disabled = !v))
  $('properties').hidden = !r
  if (r) {
    $('coords').innerHTML = ['x', 'y', 'w', 'h']
      .map(
        (k) =>
          `<label><span>${{ x: 'X', y: 'Y', w: t('宽', 'W'), h: t('高', 'H') }[k]}</span><input type="number" step="2" min="${k === 'w' || k === 'h' ? 6 : 0}" data-axis="${k}" value="${areaAt(r)[k]}"></label>`,
      )
      .join('')
    $('interval').innerHTML = ['start', 'end']
      .map(
        (k, i) =>
          `<label><span>${i ? t('结束', 'End') : t('开始', 'Start')} (s)</span><input type="number" step="0.01" min="0" data-bound="${k}" value="${+r[k].toFixed(4)}"><button class="text" data-now="${k}">${t('取当前帧', 'Use playhead')}</button></label>`,
      )
      .join('')
  }
  if (settings) summary()
  timeline()
  draw()
}
$('layers').onclick = (e) => {
  const row = e.target.closest('[data-index]')
  if (!row) return
  const i = +row.dataset.index,
    action = e.target.closest('button')?.dataset.do
  run(() =>
    edit({ eye: 'update', copy: 'duplicate', trash: 'remove' }[action] || 'select', {
      index: i,
      enabled: !doc.layers[i].enabled,
    }),
  )
}
$('coords').onchange = (e) => {
  const a = { ...areaAt(current()), [e.target.dataset.axis]: even(+e.target.value) }
  a.x = clamp(a.x, 0, v.w - 6)
  a.y = clamp(a.y, 0, v.h - 6)
  a.w = clamp(a.w, 6, v.w - a.x)
  a.h = clamp(a.h, 6, v.h - a.y)
  run(() => edit('transform', { area: a })).finally(refresh)
}
$('interval').onchange = (e) =>
  run(() => edit('update', { [e.target.dataset.bound]: +e.target.value })).finally(refresh)
$('interval').onclick = (e) => {
  if (e.target.dataset.now) run(() => edit('update', { [e.target.dataset.now]: time }))
}
$('radius').oninput = () =>
  ($('brushSize').querySelector('output').textContent = $('radius').value + ' px')
listen('[data-view]', (b) => switchView(b.dataset.view))
listen('[data-mode]', (b) => {
  const method = b.dataset.mode
  if (tool === 'brush') brushMode = method
  else mode = method
  if (current()) return edit('update', { mode: method })
  refresh()
})
$('block').oninput = (e) => ($('blockValue').textContent = e.target.value + ' px')
$('block').onchange = (e) => {
  blockSize = +e.target.value
  if (current()) run(() => edit('update', { block: blockSize })).finally(refresh)
}
listen('[data-tool]', (b) => setTool(b.dataset.tool))
click('addLayer', () => edit('select', { index: null }))
click('undo', () => edit('undo'))
click('redo', () => edit('redo'))
click('preview', () => switchView('result'))
click('cancelPreview', stop)
click('play', () => (playing ? stop() : seek(time >= v.duration - 1.01 / v.fps ? 0 : time, true)))
click('prev', () => seek(time - 1 / v.fps))
click('next', () => seek(time + 1 / v.fps))
function boundPan(x, y) {
  const maxX = Math.max(0, (geo.w - geo.ww) / 2),
    maxY = Math.max(0, (geo.h - geo.H) / 2)
  return [clamp(x, -maxX, maxX), clamp(y, -maxY, maxY)]
}
function zoomTo(next, px, py) {
  if (!geo || !v) return
  const nextZoom = clamp(next, 1, 8)
  const scale = nextZoom / zoom
  const X = (px ?? geo.ww / 2) - geo.ww / 2,
    Y = (py ?? geo.H / 2) - geo.H / 2
  pan =
    nextZoom === 1
      ? [0, 0]
      : [
          X + (geo.x + geo.w / 2 - geo.ww / 2 - X) * scale,
          Y + (geo.y + geo.h / 2 - geo.H / 2 - Y) * scale,
        ]
  zoom = nextZoom
  draw()
  pan = boundPan(...pan)
}
canvas.onwheel = (e) => {
  if (drag || !v || !geo) return
  e.preventDefault()
  const b = canvas.getBoundingClientRect()
  let x = e.clientX - b.left
  if (geo.ww < canvas.clientWidth && x > geo.ww) x -= geo.ww + 8
  zoomTo(zoom * (e.deltaY < 0 ? 1.2 : 1 / 1.2), x, e.clientY - b.top)
}
click('fit', () => zoomTo(1))
click('zoomLevel', () => zoomTo(1))
click('zoomIn', () => zoomTo(zoom * 1.25))
click('zoomOut', () => zoomTo(zoom / 1.25))
let seekTimer
$('seek').oninput = (e) => {
  if (playing) run(stop)
  time = +e.target.value
  timeline()
  clearTimeout(seekTimer)
  seekTimer = setTimeout(() => run(() => seek()), 90)
}

function effective() {
  const s = settings
  if (s.engine === 'Cpu') return 'Cpu'
  return (
    devices?.find(
      (d) => !d.error && d.codec === s.codec && (s.engine === 'Auto' || d.engine === s.engine),
    )?.engine || 'Cpu'
  )
}
function engineText() {
  return !devices && settings.engine !== 'Cpu'
    ? t('检测硬件中…', 'Detecting encoders…')
    : pretty[effective()] +
        (effective() === 'Cpu' && !['Auto', 'Cpu'].includes(settings.engine)
          ? t(' · 硬件不可用', ' · Hardware unavailable')
          : '')
}
function summary() {
  $('engine').textContent = engineText()
  $('summary').textContent = pretty[settings.format] + ' / ' + pretty[settings.codec]
  choose('[data-quality]', 'quality', settings.bitrate ? '' : settings.quality)
}
function select(k, label, values, choice = settings[k]) {
  return `<label class="field">${label}<select data-pref="${k}">${values
    .map((o) => {
      let [x, text] = Array.isArray(o) ? o : [o, pretty[o] || o]
      return `<option value="${x}" ${String(choice) === String(x) ? 'selected' : ''}>${esc(text)}</option>`
    })
    .join('')}</select></label>`
}
function opts(isBatch) {
  const s = settings,
    c = queue.config
  const codecs =
    s.format === 'Webm' ? ['Av1'] : s.format === 'Mov' ? ['Avc', 'Hevc'] : ['Avc', 'Hevc', 'Av1']
  const source = t('跟随原片', 'Source')
  const engineList = [
    ['Auto', t('自动选择', 'Automatic')],
    ...['Nvenc', 'QuickSync', 'Amf'].map((e) => [
      e,
      pretty[e] +
        (devices?.some((d) => d.codec === s.codec && d.engine === e && d.error)
          ? t(' · 不可用', ' · Unavailable')
          : ''),
    ]),
    ['Cpu', t('CPU 软件编码', 'CPU software')],
  ]
  const tip = (devices || [])
    .filter((d) => d.codec === s.codec)
    .map((d) => pretty[d.engine] + '  ' + (d.error ? localize(d.error) : t('可用', 'Available')))
    .join('\n')
  const html = `<div class="options"><section><div class="row"><h2>${isBatch ? t('导出设置', 'Export settings') : t('格式与编码', 'Format & codec')}</h2><div class="push"></div>${button('reset', t('恢复默认', 'Reset'), '', false, 'text')}</div>
 <div class="group">${['Mp4', 'Mkv', 'Mov', 'Webm'].map((f) => button(f, pretty[f], '', false, f === s.format ? 'on' : '')).join('')}</div>
 ${select('codec', t('视频编码', 'Video codec'), codecs)}
 ${select('engine', t('加速方式', 'Encoder'), engineList)}
 <div class="engineLabel" title="${esc(tip)}">${t('预计使用', 'Expected')} · ${esc(engineText())}</div>
 </section><section><h3>${t('图像', 'Video')}</h3>
 ${select('short_side', t('短边尺寸', 'Short edge'), [[0, source], ...[480, 720, 1080, 1440, 2160].map((n) => [n, n + ' px'])])}
 ${select('fps', t('帧率', 'Frame rate'), [[0, source], ...[24, 25, 30, 50, 60].map((n) => [n, n + ' fps'])])}
 ${select(
   'rate',
   t('码率控制', 'Rate control'),
   [
     ['quality', t('按画质', 'Quality')],
     ['bitrate', t('目标码率', 'Target bitrate')],
   ],
   s.bitrate ? 'bitrate' : 'quality',
 )}
 ${s.bitrate ? `<label class="field">kbps<input data-pref="bitrate" type="number" min="100" max="200000" step="100" value="${s.bitrate}"></label>` : `<label class="field">${t('画质值', 'Quality')}<input type="range" min="1" max="50" data-pref="quality" value="${s.quality}"><output>${s.quality}</output></label><div class="helper">${t('数值越小越清晰，文件通常越大。', 'Lower values give better quality and larger files.')}</div>`}
 </section><section><h3>${t('音频', 'Audio')}</h3>
 ${select('audio', t('音轨处理', 'Audio tracks'), [
   ['Keep', t('保留原音频', 'Keep audio')],
   ['Encode', t('重新编码', 'Re-encode')],
   ['Mute', t('移除音频', 'Remove audio')],
 ])}
 ${
   s.audio === 'Encode'
     ? select(
         'audio_kbps',
         t('音频码率', 'Audio bitrate'),
         [64, 96, 128, 160, 192, 256, 320].map((n) => [n, n + ' kbps']),
       )
     : ''
 }
 ${s.audio === 'Keep' ? `<div class="helper">${t('兼容时直接复制，否则转码为', 'Copy compatible tracks, otherwise encode as')} ${s.format === 'Webm' ? 'Opus' : 'AAC'}.</div>` : ''}
 ${
   isBatch
     ? `<h3>${t('批量处理', 'Batch processing')}</h3>
 ${select('parallel', t('并行任务', 'Parallel jobs'), [1, 2, 3], c.parallel)}
 ${select(
   'relative',
   t('选区时段', 'Timing'),
   [
     ['true', t('按比例', 'Proportional')],
     ['false', t('按秒数', 'Seconds')],
   ],
   c.relative,
 )}
 <div class="helper">${t('选区随每个视频尺寸自动缩放。', 'Selections scale to fit each video.')}</div>`
     : ''
 }</section></div>`
  return html
}
function mountOptions(isBatch) {
  const host = $(isBatch ? 'batchOptions' : 'singleOptions')
  const top = host.scrollTop
  host.innerHTML = opts(isBatch)
  host.scrollTop = top
  all('select,input,button', host).forEach((n) => (n.disabled = exporting || queue.started))
  host.oninput = (e) => {
    if (e.target.type === 'range') e.target.nextElementSibling.textContent = e.target.value
  }
  host.onchange = (e) => {
    const input = e.target,
      k = input.dataset.pref,
      x = input.value
    if (!k) return
    if (k === 'rate') settings.bitrate = x === 'quality' ? null : 6000
    else if (k === 'parallel') queue.config.parallel = +x
    else if (k === 'relative') queue.config.relative = x === 'true'
    else if (k === 'bitrate') settings[k] = clamp(Math.round(+x), 100, 200000)
    else settings[k] = typeof settings[k] === 'number' ? +x : x
    saveSettings()
  }
  host.onclick = (e) => {
    const key = e.target.closest('button')?.dataset.action
    if (!key) return
    if (key === 'reset')
      settings = {
        format: 'Mp4',
        codec: 'Avc',
        engine: 'Auto',
        audio: 'Keep',
        quality: 18,
        bitrate: null,
        short_side: 0,
        fps: 0,
        audio_kbps: 192,
      }
    else {
      settings.format = key
      if (key === 'Webm') settings.codec = 'Av1'
      else if (key === 'Mov' && settings.codec === 'Av1') settings.codec = 'Avc'
    }
    saveSettings()
  }
}
let changes = Promise.resolve()
function saveSettings() {
  projectStatus()
  summary()
  if (batchPage) mountOptions(true)
  if ($('output').open) singleOptions()
  const args = { ...queue.config, settings: { ...settings }, kind: 'save' }
  changes = changes.then(() => call('queue', args)).catch(toast)
}
listen('[data-quality]', (b) => {
  settings.quality = +b.dataset.quality
  settings.bitrate = null
  saveSettings()
})
function singleOptions() {
  const s = settings,
    side = s.short_side || Math.min(v.w, v.h),
    scale = side / Math.min(v.w, v.h)
  const audio = s.audio === 'Mute' ? 0 : s.audio === 'Keep' ? v.audioRate : s.audio_kbps * v.audio
  const estimate = s.bitrate
    ? '  ·  ≈ ' + (((s.bitrate + audio) * v.duration) / 8000).toFixed(1) + ' MB'
    : ''
  $('exportMeta').innerHTML =
    `<div class="truncate">${esc(nameOf(v.path))}</div><div class="helper">${even(v.w * scale)} × ${even(v.h * scale)} · ${s.fps || +v.fps.toFixed(2)} fps · ${clock(v.duration)}${estimate}</div>`
  mountOptions(false)
  if (!exporting)
    $('singleActions').innerHTML = button(
      'save',
      t('选择位置并导出', 'Save video as…'),
      'export',
      false,
      'primary wide',
    )
}
click('export', async () => {
  await stop()
  singleOptions()
  $('output').showModal()
})
$('output').oncancel = (e) => {
  if (exporting) e.preventDefault()
}
$('singleActions').onclick = (e) =>
  run(async () => {
    const action = e.target.closest('button')?.dataset.action
    if (action === 'cancel') return call('progress', { cancel: true })
    if (action === 'reveal') return call('reveal', { path: $('singleActions').dataset.path })
    if (action !== 'save' || exporting) return
    await changes
    if (!(await call('export', { settings, en: en() }))) return
    exporting = true
    mountOptions(false)
    $('output').querySelector('.close').disabled = true
    try {
      while (true) {
        const p = await call('progress')
        if (!p.running) {
          if (p.error) {
            $('singleActions').innerHTML = button(
              'save',
              t('选择位置并导出', 'Save video as…'),
              'export',
              false,
              'primary wide',
            )
            toast(p.error)
          } else {
            $('singleActions').dataset.path = p.dest
            $('singleActions').innerHTML =
              `<div class="row"><span>${t('已完成', 'Complete')} · ${pretty[p.engine]} ${p.fallback ? t('已回退', 'Fallback') : ''}</span><div class="push"></div>${button('reveal', t('打开目录', 'Show folder'), 'folder')}</div>`
          }
          break
        }
        $('singleActions').innerHTML =
          `<div class="row">${p.engine ? pretty[p.engine] : t('正在分析…', 'Analyzing…')} · ${Math.floor(p.progress * 100)}%<div class="push"></div>${button('cancel', t('取消', 'Cancel'))}</div><progress value="${p.progress}"></progress>`
        await new Promise((r) => setTimeout(r, 280))
      }
    } finally {
      exporting = false
      $('output').querySelector('.close').disabled = false
      mountOptions(false)
    }
  })
function showPage(batch) {
  document.body.classList.toggle('inBatch', batch)
  batchPage = batch
  $('batch').hidden = !batch
  $('editor').hidden = batch
  $('editorTab').classList.toggle('on', !batch)
  $('batchTab').classList.toggle('on', batch)
  $('count').textContent = queue.items.length || ''
  $('editorTab').disabled = queue.started
  refresh()
  if (batch) renderQueue()
}
let pollTimer
async function batch(kind, args = {}) {
  await changes
  queue = await call('queue', { kind, ...args })
  $('count').textContent = queue.items.length || ''
  $('editorTab').disabled = queue.started
  if (batchPage) renderQueue(kind !== 'poll' || !queue.started)
  clearTimeout(pollTimer)
  if (queue.started) pollTimer = setTimeout(() => run(() => batch('poll')), 320)
}
async function enterBatch(include = true) {
  if (batchPage) return
  await stop()
  await batch('template', { force: editingTemplate, include })
  editingTemplate = false
  showPage(true)
}
async function addPaths(paths) {
  if (!paths?.length) return
  if (!batchPage) await enterBatch(false)
  await batch('add', { paths })
}
async function pick(multiple = false, folder = false) {
  if (playing) await stop()
  const result = await call('pick', { multiple, folder, en: en() })
  if (!result) return
  if (multiple || folder) return addPaths(folder ? [result] : result)
  return openVideo(result)
}
function renderQueue(options = true) {
  const q = queue,
    items = q.items,
    c = q.config,
    tpl = q.template,
    locked = q.started
  const wait = items.filter((j) => j.status === 'Waiting').length,
    done = items.filter((j) => j.status === 'Complete').length,
    failed = items.filter((j) => j.status === 'Failed').length
  $('addFolder').disabled = $('addVideos').disabled = locked
  if (options) {
    mountOptions(true)
    const source = tpl?.video || items[0]?.path
    $('recipe').innerHTML =
      `<div class="row"><label>${t('共享选区', 'Template')}</label><span class="truncate" title="${esc(source)}">${tpl ? esc(nameOf(tpl.video)) + ' · ' + tpl.count + ' ' + t('个选区', 'regions') : t('先选一个视频绘制水印', 'Mark a watermark in a video')}</span><div class="push"></div>${button('apply', t('套用当前选区', 'Use current'), '', locked || !enabled())}${button('edit', t('编辑选区', 'Edit'), '', locked || !source)}</div>
  <div class="row"><label>${t('输出位置', 'Output')}</label><span class="truncate" title="${esc(c.folder)}">${esc(c.folder || t('各视频所在目录', 'Source folders'))}</span><div class="push"></div>${c.folder ? button('source', t('重置', 'Reset'), '', locked) : ''}${button('folder', t('选择目录', 'Choose folder'), 'folder', locked)}</div>
  <div class="row"><label>${t('文件命名', 'Filename')}</label><input id="pattern" value="${esc(c.pattern)}" ${locked ? 'disabled' : ''}><span class="helper">${t('{name} 原名 · {n} 序号 · 重名自动编号', '{name} original · {n} index · conflicts numbered')}</span></div>
  ${q.warning ? `<div class="warn">${esc(localize(q.warning))}</div>` : ''}`
    $('pattern').oninput = (e) => {
      queue.config.pattern = e.target.value
      saveSettings()
    }
  }
  $('controls').innerHTML =
    (locked
      ? button(
          q.paused ? 'resume' : 'pause',
          q.paused ? t('继续全部', 'Resume all') : t('暂停全部', 'Pause all'),
          q.paused ? 'play' : 'pause',
          false,
          'primary',
        ) + button('cancel', t('取消全部', 'Cancel all'))
      : button('start', t('开始处理', 'Start batch'), 'play', !tpl || !wait, 'primary')) +
    `<span class="dim">${done}/${items.length} ${t('完成', 'done')} · ${wait} ${t('等待', 'waiting')} · ${failed} ${t('失败', 'failed')}</span><div class="push"></div>` +
    (failed ? button('retry', t('重试失败', 'Retry failed'), '', locked) : '') +
    (done ? button('completed', t('清除完成', 'Clear done'), '', locked) : '') +
    button('clear', t('清空', 'Clear'), '', locked || !items.length)
  $('jobs').innerHTML =
    items
      .map((j) => {
        const running = j.status === 'Running',
          waiting = j.status === 'Waiting',
          complete = j.status === 'Complete'
        const status = j.paused ? t('已暂停', 'Paused') : statusName(j.status)
        const actions = running
          ? button(
              j.paused ? 'resume' : 'pause',
              j.paused ? t('继续', 'Resume') : t('暂停', 'Pause'),
              '',
              q.paused,
            ) + button('cancel', t('取消', 'Cancel'))
          : complete
            ? button('reveal', t('打开目录', 'Show folder'))
            : waiting
              ? locked
                ? button('cancel', t('取消', 'Cancel'))
                : button('edit', t('编辑选区', 'Edit selection'))
              : button('retry', t('重新排队', 'Requeue'))
        const speed =
          running && j.speed
            ? ` · ${j.speed[0].toFixed(2)}× · ${t('剩余', 'ETA')} ${clock(j.speed[1]).split('.')[0]}`
            : ''
        const detail =
          (running ? Math.floor(j.progress * 100) + '% · ' : '') +
          (pretty[j.encoder] ? pretty[j.encoder] + ' · ' : '') +
          (localize(j.detail) || j.path) +
          speed
        return `<div class="job" data-job="${j.id}"><div class="row"><span class="tag ${j.status === 'Failed' ? 'warn' : ''}">${status}</span><strong class="truncate" title="${esc(j.path)}">${esc(nameOf(j.path))}</strong><div class="push"></div>${actions}${locked ? '' : button('remove', '', 'x', false, 'square bare')}</div>
  <div class="helper truncate" title="${esc(detail)}">${esc(detail)}</div>${running ? `<progress value="${j.progress}"></progress>` : ''}${complete ? `<div class="helper truncate" title="${esc(j.dest)}">${esc(j.dest)}</div>` : ''}</div>`
      })
      .join('') ||
    `<div class="emptyLayers">${icon('layers')}${t('拖入多个视频或文件夹，开始批量处理', 'Drop videos or a folder here')}</div>`
}
$('batch').onclick = (e) =>
  run(async () => {
    if (e.target.closest('#batchOptions')) return
    const act = e.target.closest('button')?.dataset.action
    if (!act) return
    const id = +e.target.closest('[data-job]')?.dataset.job || null,
      item = queue.items.find((j) => j.id === id)
    if (act === 'edit')
      return openVideo(item?.path || queue.template?.video || queue.items[0]?.path, true)
    if (act === 'apply') return batch('template', { force: true })
    if (act === 'reveal') return call('reveal', { path: item.dest })
    if (act === 'folder' || act === 'source') {
      const path = act === 'folder' ? await call('pick', { folder: true }) : null
      if (path || act === 'source') await batch('save', { folder: path })
      return
    }
    if (act === 'start') return batch('start', { ...queue.config, settings })
    await batch(act, { id })
  })
click('batchTab', () => enterBatch())
click('editorTab', () => showPage(false))
click('open', () => pick())
click('pick', () => pick())
click('addVideos', () => pick(true))
click('addFolder', () => pick(false, true))

document.addEventListener('keydown', (e) => {
  if (
    document.querySelector('dialog[open]') ||
    (e.target !== $('seek') && /INPUT|SELECT|TEXTAREA/.test(e.target.tagName))
  )
    return
  const key = e.key.toLowerCase()
  if (e.ctrlKey && key === 'o') {
    e.preventDefault()
    if (!queue?.started) run(() => pick(batchPage))
    return
  }
  if (batchPage || !v) return
  if (e.ctrlKey) {
    const action =
      key === 'd'
        ? 'duplicate'
        : key === 'y' || (key === 'z' && e.shiftKey)
          ? 'redo'
          : key === 'z'
            ? 'undo'
            : null
    if (action) {
      e.preventDefault()
      run(() => edit(action))
    }
    return
  }
  if (key === ' ') {
    e.preventDefault()
    peek = true
    draw()
  }
  if (key === 'k' && current() && !e.repeat) run(() => edit('key'))
  if (key === 'delete') run(() => edit('remove'))
  if (key === 'escape') {
    if (drag) {
      drag = null
      draw()
    } else run(() => edit('select', { index: null }))
  }
  if (['r', 'b', 'e'].includes(key)) setTool({ r: 'rect', b: 'brush', e: 'erase' }[key])
  if (key === '[' || key === ']') {
    $('radius').value = +$('radius').value + (key === '[' ? -4 : 4)
    $('radius').oninput()
  }
  if (['1', '2', '3', '4'].includes(key))
    run(() => switchView(['edit', 'result', 'side', 'wipe'][+key - 1]))
  if (key === 'arrowleft' || key === 'arrowright') {
    e.preventDefault()
    const dir = key === 'arrowleft' ? -1 : 1
    run(() => (e.altKey ? jumpKey(dir) : seek(time + dir / v.fps)))
  }
})
document.addEventListener('keyup', (e) => {
  if (e.key === ' ') {
    peek = false
    draw()
  }
})
window.addEventListener('blur', () => {
  peek = false
  draw()
})
async function start() {
  initAppearance()
  initProjects()
  initMotion()
  language()
  const init = await call('init')
  queue = init.queue
  settings = queue.config.settings
  $('demo').hidden = !init.example
  click('demo', () => openVideo(init.example))
  showPage(!init.file && queue.items.some((j) => j.status === 'Waiting'))
  const listen = window.__TAURI__.event.listen
  await listen('confirm-exit', () =>
    run(async () => {
      if (trackingActive) {
        const done = new Promise((resolve) =>
          $('tracking').addEventListener('close', resolve, { once: true }),
        )
        $('cancelTrack').click()
        await done
      }
      if (await mayLeave()) await call('closeConfirmed')
    }),
  )
  await listen('tauri://drag-enter', () => {
    if (!queue.started && !document.querySelector('dialog[open]')) $('drop').hidden = false
  })
  await listen('tauri://drag-leave', () => ($('drop').hidden = true))
  await listen('tauri://drag-drop', ({ payload }) => {
    $('drop').hidden = true
    if (queue.started || document.querySelector('dialog[open]')) return
    run(() =>
      payload.paths.length === 1 && /\.wmstudio$/i.test(payload.paths[0])
        ? openVideo(payload.paths[0])
        : batchPage || payload.paths.length > 1
          ? addPaths(payload.paths)
          : openVideo(payload.paths[0]),
    )
  })
  run(async () => {
    devices = await call('devices')
    summary()
    if (batchPage) mountOptions(true)
    if ($('output').open) singleOptions()
  })
  if (init.check) window.testFile = init.file
  else if (init.file) await openVideo(init.file)
}
window.studioReady = start().catch((e) => {
  toast(e)
  throw e
})
