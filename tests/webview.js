;(async function smoke() {
  const rpc = (op, args = {}) => window.__TAURI__.core.invoke('studio', { op, args })
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms)),
    capture = async (label) => {
      await sleep(210)
      await rpc('capture', { label })
      await sleep(label === 'empty' ? 1150 : 430)
    }
  const report = { passed: [], errors: [] }
  const check = (ok, name) => {
    if (!ok) throw Error(name)
    report.passed.push(name)
  }
  const saved = localStorage.getItem('studio-v1')
  window.addEventListener('error', (e) => report.errors.push(e.message))
  try {
    await window.studioReady
    check(typeof queue !== 'undefined' && !!queue, 'startup')
    prefs = { ...defaults }
    language()
    // Capture documentation without opening a user's video or loading their queue.
    if (!window.testFile) {
      for (let i = 0; !devices && i < 120; i++) await sleep(100)
      for (const locale of ['zh', 'en']) {
        prefs = { ...defaults }
        language()
        if (locale === 'en') $('lang').click()
        await sleep(350)
        check($('open').textContent.trim() === (locale === 'en' ? 'Open video' : '打开视频'), locale + ' editor')
        await capture('editor' + locale)
        $('appearance').click()
        await sleep(150)
        document.querySelector('[data-theme="light"]').click()
        await sleep(150)
        $('hex').value = '#7357d8'
        $('hex').dispatchEvent(new Event('change', { bubbles: true }))
        await sleep(300)
        check($('prefs').open && !dark && prefs.language === locale, locale + ' appearance')
        await capture('appearance' + locale)
        $('prefs').close()
        await sleep(200)
      }
      return
    }
    await capture('empty')
    $('appearance').click()
    await sleep(100)
    document.querySelector('[data-locale="en"]').click()
    await sleep(100)
    document.querySelector('[data-theme="light"]').click()
    await sleep(100)
    $('hex').value = '#7357d8'
    $('hex').dispatchEvent(new Event('change', { bubbles: true }))
    await capture('theme')
    check(
      en() && !dark && JSON.parse(localStorage.getItem('studio-v1')).tint === '#7357d8',
      'locale and theme saved',
    )
    $('prefs').close()
    await openVideo(window.testFile)
    check(!!before && v.w === 1440, 'load RGB')
    const b = canvas.getBoundingClientRect()
    const point = (type, x, y) =>
      canvas.dispatchEvent(
        new PointerEvent(type, {
          bubbles: true,
          button: 0,
          pointerId: 9,
          clientX: b.left + geo.x + geo.k * x,
          clientY: b.top + geo.y + geo.k * y,
        }),
      )
    point('pointerdown', 1080, 584)
    point('pointermove', 1262, 682)
    point('pointerup', 1262, 682)
    await Promise.resolve()
    await pendingEdit
    check(Math.abs(current().area.w - 182) <= 4, 'draw rectangle')
    await capture('edit')
    await edit('duplicate')
    await edit('undo')
    check(doc.layers.length === 1 && doc.redo, 'undo')
    await edit('redo')
    await edit('remove')
    await edit('select', { index: null })
    await edit('stroke', {
      points: [
        [60, 50],
        [120, 80],
      ],
      radius: 12,
      erase: false,
    })
    check(!!current().mask, 'brush')
    await edit('stroke', { points: [[60, 50]], radius: 5, erase: true })
    await edit('remove')
    prefs = { ...defaults }
    language()
    await switchView('side')
    check(!!after, 'repair')
    await capture('side')
    await switchView('wipe')
    let playTask = seek(0, true)
    await sleep(1300)
    await stop()
    await playTask
    check(time > 0, 'playback')
    $('export').click()
    await sleep(250)
    await capture('export')
    check($('output').open, 'export dialog')
    $('output').close()
    await enterBatch()
    check(queue.template?.count === 1 && queue.items.length === 1, 'template')
    await batch('save', { folder: 'checks', pattern: 'tauri-test-{n}' })
    await capture('batch')
    await batch('start')
    await batch('pause')
    check(queue.paused, 'queue pause')
    await batch('resume')
    prefs.language = 'en'
    language()
    await capture('compact')
    await capture('small')
    for (let i = 0; i < 240 && queue.started; i++) await sleep(175)
    report.item = queue.items[0]
    check(report.item.status === 'Complete', 'native export')
    await capture('done')
    showPage(false)
    await switchView('edit')
    await capture('smallEdit')
    report.sideHeight = [
      $('interval').getBoundingClientRect().bottom,
      document.querySelector('.foot').getBoundingClientRect().top,
    ]
    $('export').click()
    await sleep(250)
    await capture('smallOutput')
    check($('output').scrollHeight <= $('output').clientHeight + 1, 'export fits')
    $('output').close()
    report.viewport = [innerWidth, innerHeight]
    report.overflow = document.body.scrollWidth - innerWidth
    check(report.overflow <= 1, 'compact width')
  } catch (e) {
    report.errors.push(String(e), e?.stack)
    try {
      await capture('failure')
    } catch {}
  } finally {
    if (saved === null) localStorage.removeItem('studio-v1')
    else localStorage.setItem('studio-v1', saved)
    await rpc('check', report)
    await sleep(200)
    await rpc('finish')
  }
})()
