'use strict'

// Match Region::area_at, including the two-pixel YUV grid and endpoint holds.
function firstKeyAfter(keys, at) {
  let lo = 0,
    hi = keys.length
  while (lo < hi) {
    const mid = (lo + hi) >>> 1
    if (keys[mid].time <= at) lo = mid + 1
    else hi = mid
  }
  return lo
}
function areaAt(r, at = time) {
  if (!r?.keys?.length) return r?.area
  const keys = r.keys,
    i = firstKeyAfter(keys, at + 1e-8)
  const a = keys[Math.max(i - 1, 0)],
    b = keys[i]
  if (!i || !b || r.hold) return { ...r.area, x: a.x, y: a.y }
  const u = clamp((at - a.time) / (b.time - a.time), 0, 1)
  return { ...r.area, x: even(a.x + (b.x - a.x) * u), y: even(a.y + (b.y - a.y) * u) }
}

let markerLayer,
  markerLocale,
  pathVisible = true,
  trackingActive = false,
  trackNotice = null
function renderMarkers(r) {
  if (markerLayer === r && markerLocale === en()) return
  markerLayer = r
  markerLocale = en()
  const keys = r?.keys || []
  // Bound DOM work for dense automatic tracks. All keys remain accessible via navigation.
  const stride = Math.max(1, Math.ceil(keys.length / 420))
  let html = ''
  for (let i = 0; i < keys.length; i++) {
    if (i % stride && i !== keys.length - 1) continue
    const k = keys[i]
    const label = t('关键帧 ', 'Keyframe ') + (i + 1) + ' · ' + clock(k.time)
    html += `<button data-key="${i}" aria-label="${label}" title="${label}" style="left:${(100 * k.time) / v.duration}%"></button>`
  }
  $('markers').innerHTML = html
}
function keyState() {
  const keys = current()?.keys || []
  const tol = v ? 0.45 / v.fps : 0
  const next = firstKeyAfter(keys, time + tol)
  const onKey = next > 0 && Math.abs(keys[next - 1].time - time) <= tol
  return { keys, next, prev: next - (onKey ? 2 : 1), onKey }
}
function updateMotion() {
  const r = current()
  const showNotice =
    trackNotice?.revision === doc.revision && trackNotice?.index === doc.selected && !!r
  $('trackNotice').hidden = !showNotice
  if (showNotice) {
    $('restoreEnd').hidden = !trackNotice.trimmed
    $('trackNotice').querySelector('span').textContent = trackNotice.trimmed
      ? t(
          '目标丢失，修复已在 ' + clock(r.end) + ' 停止。',
          'Target lost. Repair stops at ' + clock(r.end) + '.',
        )
      : t(
          '目标丢失，后续关键帧已保留。请校正中间的轨迹。',
          'Target lost. Later keys were kept. Check the path in between.',
        )
  }
  $('motion').hidden = !r
  $('motionBadge').hidden = !r?.keys?.length
  renderMarkers(r)
  if (!r || !v) return
  const { keys, next, prev, onKey } = keyState()
  const a = areaAt(r)
  for (const input of all('input[data-axis]', $('coords'))) {
    if (input !== document.activeElement) input.value = a[input.dataset.axis]
  }
  $('motionTip').hidden = !!keys.length
  $('motionOptions').hidden = !keys.length
  $('prevKey').disabled = prev < 0
  $('nextKey').disabled = next >= keys.length
  $('keyframe').classList.toggle('filled', onKey)
  $('keyframe').setAttribute('aria-pressed', onKey)
  $('keyframe').querySelector('span').textContent = onKey
    ? t('移除关键帧', 'Remove key')
    : t('添加关键帧', 'Add key')
  $('keyCount').textContent = keys.length ? next + ' / ' + keys.length : ''
  $('motionBadge').textContent = onKey
    ? t('关键帧', 'Keyframe')
    : r.hold
      ? t('定点跳转', 'Hold')
      : t('平滑移动', 'Linear')
  $('interpolation').value = r.hold ? 'hold' : 'linear'
  $('showPath').classList.toggle('on', pathVisible)
  $('showPath').setAttribute('aria-pressed', pathVisible)
  const start = Math.round(time * v.fps) / v.fps
  const end = Math.min(r.end, keys[next]?.time ?? r.end)
  const canTrack = r.enabled && start + 1e-7 >= r.start && end - start > 1 / v.fps + 1e-7
  $('autoTrack').disabled = !canTrack || !!r.hold || trackingActive
  $('autoTrack').title = r.hold
    ? t('切换到平滑移动后可自动跟踪', 'Choose Linear to track forward')
    : !canTrack
      ? t(
          '请启用选区，在生效时段内留出至少两帧',
          'Enable the selection and leave at least two active frames',
        )
      : tr($('autoTrack').dataset.tip)
  const active = onKey ? $('markers').querySelector(`[data-key="${next - 1}"]`) : null
  const prior = $('markers').querySelector('.active')
  if (active !== prior) {
    prior?.classList.remove('active')
    active?.classList.add('active')
  }
}
function drawPath(r, x, y, k) {
  if (!pathVisible || !r?.enabled || !r.keys?.length) return
  ctx.save()
  const project = (p) => [x + (p.x + r.area.w / 2) * k, y + (p.y + r.area.h / 2) * k]
  const stride = Math.ceil(r.keys.length / 1000)
  const visible = r.keys.filter((p, i) => !(i % stride) || i === r.keys.length - 1)
  if (!r.hold) {
    ctx.beginPath()
    for (const p of visible) ctx.lineTo(...project(p))
    ctx.lineWidth = 3
    ctx.strokeStyle = '#10131b99'
    ctx.stroke()
    ctx.lineWidth = 1.5
    ctx.strokeStyle = prefs.tint
    ctx.setLineDash([5, 4])
    ctx.stroke()
  }
  ctx.setLineDash([])
  ctx.strokeStyle = '#161d2ac0'
  ctx.lineWidth = 1
  ctx.fillStyle = prefs.tint
  for (const p of visible) {
    const [px, py] = project(p)
    ctx.beginPath()
    ctx.arc(px, py, visible.length > 90 ? 2 : 3.4, 0, Math.PI * 2)
    ctx.fill()
    ctx.stroke()
  }
  ctx.restore()
}
async function jumpKey(direction) {
  const { keys, prev, next } = keyState()
  const k = keys[direction < 0 ? prev : next]
  if (k) await seek(k.time)
}
async function trackForward() {
  if (!current() || trackingActive || $('autoTrack').disabled) return
  await pendingEdit.catch(() => {})
  await stop()
  const modal = $('tracking')
  trackingActive = true
  $('cancelTrack').disabled = false
  $('trackProgress').value = 0
  $('trackPercent').textContent = '0%'
  modal.showModal()
  let result
  const timer = setInterval(async () => {
    const p = await call('trackProgress').catch(() => null)
    if (p !== null && modal.open) {
      $('trackProgress').value = p
      $('trackPercent').textContent = p + '%'
    }
  }, 140)
  try {
    result = await call('track', { time })
  } finally {
    clearInterval(timer)
    trackingActive = false
    modal.close()
  }
  doc = result.doc
  trackNotice = result.lost
    ? {
        revision: doc.revision,
        index: doc.selected,
        trimmed: result.trimmed,
        end: result.previousEnd,
      }
    : null
  view = 'edit'
  after = null
  refresh()
  await seek(result.until)
  if (!result.lost) {
    toast(
      t(
        '跟踪完成，已记录 ' + result.count + ' 个位置。可拖动选区校正。',
        'Tracked ' + result.count + ' positions. Drag the selection to correct the path.',
      ),
    )
  }
}
function initMotion() {
  click('dismissNotice', () => {
    trackNotice = null
    updateMotion()
  })
  click('restoreEnd', () => {
    if (trackNotice) return edit('update', { end: trackNotice.end })
  })
  click('keyframe', () => edit('key'))
  click('prevKey', () => jumpKey(-1))
  click('nextKey', () => jumpKey(1))
  click('clearKeys', () => edit('clearKeys'))
  click('showPath', () => {
    pathVisible = !pathVisible
    updateMotion()
    draw()
  })
  $('interpolation').onchange = (e) => run(() => edit('hold', { hold: e.target.value === 'hold' }))
  $('markers').onclick = (e) => {
    const b = e.target.closest('button')
    const k = b && current()?.keys?.[+b.dataset.key]
    if (k) run(() => seek(k.time))
  }
  click('autoTrack', trackForward)
  click('cancelTrack', async () => {
    $('cancelTrack').disabled = true
    await call('trackProgress', { cancel: true })
  })
  $('tracking').oncancel = (e) => {
    e.preventDefault()
    $('cancelTrack').click()
  }
}
