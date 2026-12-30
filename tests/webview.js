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
  const previousHistory = localStorage.getItem(historyKey)
  localStorage.removeItem(historyKey)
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
        check(
          $('open').textContent.trim() === (locale === 'en' ? 'Open video' : '打开视频'),
          locale + ' editor',
        )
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
      localStorage.setItem(historyKey, 'broken')
      check(!readRecent().length, 'invalid recent history safely ignored')
      const exampleRows = [
        ['Travel', 'Mountain lake', 3, true],
        ['Studio', 'Interview · 02', 5, false],
        ['Travel', 'Sunset', 2, false],
        ['Studio', 'City walk', 1, false],
      ].map(([folder, title, count, pinned], i) => ({
        path: 'D:\\Video\\' + folder + '\\' + title + '.wmstudio',
        time: Date.now() - 86400000 * i, count, pinned,
      }))
      storeRecent(exampleRows)
      for (const locale of ['zh', 'en']) {
        prefs = { ...defaults, language: locale }
        language()
        await showLibrary()
        check($('library').open && all('.recentOpen').length === 4, locale + ' library')
        await capture('projects' + locale)
        $('library').close()
      }
      await showLibrary()
      $('findProject').value = 'TRAVEL'
      $('findProject').dispatchEvent(new Event('input'))
      check(all('.recentOpen').length === 2, 'search by folder')
      $('clearRecent').click()
      await sleep(50)
      check(readRecent().length === 1 && readRecent()[0].pinned, 'keep pinned projects')
      document.querySelector('.recentRow .pinned').click()
      check(!readRecent()[0].pinned, 'unpin')
      document.querySelector('.recentRow button:last-child').click()
      check(!readRecent().length, 'remove history entry')
      $('library').close()
      check(!$('demo').hidden, 'bundled example available')
      $('demo').click()
      for (let i = 0; (!v || opening) && i < 150; i++) await sleep(40)
      check(
        current()?.keys?.length === 3 && !doc.project && !dirtyProject() && time === 3,
        'open portable example as a copy',
      )
      await switchView('side')
      check(!!after && !doc.modified, 'example preview')
      check(!readRecent().length, 'demo does not enter project history')
      await capture('demoSplit')
      return
    }
    if (/motion-demo\.mp4$/i.test(window.testFile)) {
      await openVideo(window.testFile)
      check(!!before && v.w === 960 && v.h === 540, 'load motion fixture')
      const a = { x: 82, y: 270, w: 172, h: 58 }
      await edit('rect', { area: a, mode: 'Light' })
      check(!$('motion').hidden && !current().keys, 'static selection')
      $('seek').focus()
      $('seek').dispatchEvent(new KeyboardEvent('keydown', { key: 'k', bubbles: true }))
      await sleep(50)
      await pendingEdit
      check(current().keys?.length === 1, 'key shortcut from timeline')
      $('seek').blur()
      await seek(2)
      await edit('transform', { area: { ...a, x: 322, y: 330 } })
      await seek(1)
      check(
        areaAt(current()).x === 202 && +document.querySelector('[data-axis="x"]').value === 202,
        'linear key interpolation',
      )
      await edit('hold', { hold: true })
      check(areaAt(current()).x === a.x && $('autoTrack').disabled, 'hold positions')
      await jumpKey(1)
      check(Math.abs(time - 2) < 0.01 && $('keyframe').classList.contains('filled'), 'jump to key')
      await edit('clearKeys')
      check(!current().keys && current().area.x === 322, 'freeze at playhead')
      await edit('undo')
      await jumpKey(-1)
      await edit('clearKeys')
      check(time === 0 && current().area.x === a.x, 'restore path and jump back')
      const cancelling = trackForward()
      for (let i = 0; !$('tracking').open && i < 80; i++) await sleep(10)
      await sleep(55)
      $('cancelTrack').click()
      try {
        await cancelling
      } catch (e) {
        if (String(e) !== '已取消') throw e
      }
      check(!current().keys && !$('tracking').open, 'cancel without changes')
      await trackForward()
      const auto = current().keys
      report.keys = auto
      check(
        auto?.length >= 2 && time > 5.8 && Math.abs(areaAt(current()).x - 708) <= 6,
        'track to end',
      )
      await edit('undo')
      check(!current().keys, 'undo whole pass')
      await edit('redo')
      check(
        current().keys.length === auto.length && $('markers').children.length === auto.length,
        'redo and timeline markers',
      )
      await seek(3)
      $('toast').hidden = true
      for (let i = 0; !devices && i < 120; i++) await sleep(100)
      await capture('motionzh')
      prefs.language = 'en'
      language()
      check(
        $('autoTrack').textContent === 'Track forward' &&
          $('projectMenu').textContent.includes('Project'),
        'English motion and project controls',
      )
      await capture('motionen')
      $('projectMenu').click()
      await sleep(100)
      check(!$('projectList').hidden && !$('saveProject').disabled, 'project dropdown')
      await capture('projectMenu')
      projectList(false)
      const prev = { ...geo }
      zoomTo(2, geo.x + geo.w * 0.65, geo.y + geo.h * 0.5)
      check(geo.k === prev.k * 2 && $('zoomLevel').textContent === '200%', 'anchored zoom')
      const dragStart = areaAt(current())
      const bounds = canvas.getBoundingClientRect()
      for (const [event, dx, dy] of [
        ['pointerdown', 0, 0],
        ['pointermove', 32, -12],
        ['pointerup', 32, -12],
      ]) {
        canvas.dispatchEvent(
          new PointerEvent(event, {
            bubbles: true,
            button: 0,
            pointerId: 11,
            clientX: bounds.left + geo.x + geo.k * (dragStart.x + dragStart.w / 2 + dx),
            clientY: bounds.top + geo.y + geo.k * (dragStart.y + dragStart.h / 2 + dy),
          }),
        )
      }
      await sleep(50)
      await pendingEdit
      check(
        areaAt(current()).x === dragStart.x + 32 &&
          areaAt(current()).y === dragStart.y - 12 &&
          current().keys.length === auto.length,
        'correct a tracked point at 2x zoom',
      )
      await edit('undo')
      zoomTo(1)
      await switchView('side')
      check(!!after, 'aligned light preview')
      await capture('motionSplit')
      await switchView('edit')
      $('seek').value = '1.0'
      $('seek').dispatchEvent(new Event('input'))
      await sleep(320)
      await seek(3)
      const chooseMethod = async (value) => {
        document.querySelector('[data-mode="' + value + '"]').click()
        await sleep(25)
        await pendingEdit
        check(current().mode === value && document.querySelector('.modes .on').dataset.mode === value,
          'select ' + value)
      }
      await chooseMethod('Dark')
      check($('methodHint').textContent.includes('bright'), 'localized dark method')
      await chooseMethod('Black')
      await switchView('side')
      check(!!after && $('mosaicSize').hidden, 'blackout preview')
      await chooseMethod('Mosaic')
      check(view === 'side' && !!after, 'method switch preserves split preview')
      check(!$('mosaicSize').hidden && +$('block').value === 16, 'default mosaic')
      $('block').value = '32'
      for (const type of ['input', 'change']) $('block').dispatchEvent(new Event(type))
      await sleep(30)
      await pendingEdit
      check(view === 'side' && !!after, 'slider refreshes split preview')
      check(current().block === 32 && $('blockValue').textContent === '32 px', 'block size')
      await edit('undo')
      check(current().block === 16 && +$('block').value === 16, 'undo block size')
      await edit('redo')
      await switchView('side')
      check(!!after && current().block === 32, 'mosaic preview')
      await capture('mosaic')
      prefs.language = 'zh'
      language()
      check(document.querySelector('.layerMethod').textContent === '马赛克', 'localized layer method')
      await capture('mosaiczh')
      prefs.language = 'en'
      language()
      await switchView('edit')
      settings.quality = 15
      check(dirtyProject() && (await saveProject()), 'save project')
      const savedPath = doc.project
      check(savedPath?.endsWith('.wmstudio') && !dirtyProject(), 'project saved clean')
      check(readRecent()[0]?.path === savedPath, 'saved project enters history')
      $('recentProjects').click()
      await sleep(80)
      check($('library').open, 'open project manager')
      document.querySelector('.recentRow button[aria-pressed]').click()
      check(readRecent()[0].pinned, 'pin project')
      $('library').close()
      await edit('remove')
      const rejected = openVideo(window.testFile)
      for (let i = 0; !$('unsaved').open && i < 80; i++) await sleep(10)
      check($('unsaved').open, 'warn on unsaved changes')
      $('stay').click()
      await rejected
      check(!doc.layers.length && dirtyProject(), 'cancel open')
      await edit('undo')
      check(!dirtyProject(), 'undo back to saved state')
      settings.quality = 23
      await showLibrary()
      document.querySelector('.recentOpen').click()
      for (let i = 0; !$('unsaved').open && i < 80; i++) await sleep(10)
      check($('unsaved').open, 'warn on modified export settings')
      $('discard').click()
      for (let i = 0; opening && i < 200; i++) await sleep(30)
      check(!opening && readRecent().length === 1 && readRecent()[0].pinned, 'reopen and deduplicate')
      check(
        doc.project === savedPath &&
          current().keys.length === auto.length &&
          Math.abs(time - 3) < 0.01 &&
          current().mode === 'Mosaic' && current().block === 32 &&
          settings.quality === 15,
        'round trip',
      )
      await enterBatch()
      await batch('save', { folder: 'checks', pattern: 'motion-clean-{n}' })
      await batch('start', { settings: { ...settings, engine: 'Cpu' } })
      for (let i = 0; i < 280 && queue.started; i++) await sleep(125)
      report.item = queue.items[0]
      check(report.item.status === 'Complete', 'motion batch export')
      showPage(false)
      await capture('compact')
      await capture('motionSmall')
      for (const id of ['motion', 'transport', 'editor']) {
        const el = $(id)
        check(el.scrollWidth <= el.clientWidth + 1, 'compact ' + id)
      }
      check(document.querySelector('header').scrollWidth <= innerWidth + 1, 'compact header')
      check(all('[data-mode]').every((b) => b.scrollWidth <= b.clientWidth + 1), 'compact methods')
      await openVideo(window.testFile.replace('motion-demo.mp4', 'motion-cut.mp4'))
      await edit('rect', { area: a, mode: 'Fill' })
      await trackForward()
      check(
        Math.abs(current().end - 3) < 0.04 && !$('trackNotice').hidden,
        'repair stops on lost target',
      )
      await capture('lost')
      $('restoreEnd').click()
      await sleep(80)
      await pendingEdit
      check(current().end > 5.9 && $('trackNotice').hidden, 'restore original interval')
      await edit('remove')
      await seek(0)
      await edit('rect', { area: { x: 200, y: 40, w: 82, h: 30 }, mode: 'Fill' })
      $('autoTrack').click()
      await sleep(800)
      check(
        !$('tracking').open && !$('toast').hidden && $('toast').textContent.includes('edges'),
        'low contrast feedback',
      )
      check(!current().keys, 'weak features do not change selection')
      $('toast').hidden = true
      await rpc('tryClose')
      for (let i = 0; !$('unsaved').open && i < 100; i++) await sleep(20)
      check($('unsaved').open, 'native close guards unsaved work')
      await capture('confirmExit')
      $('stay').click()
      await sleep(150)
      check(!$('unsaved').open && !!current(), 'cancel native close')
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
    check(!!current().mask && current().mode === 'Fill', 'brush')
    await edit('select', { index: null })
    setTool('brush')
    document.querySelector('[data-mode="Black"]').click()
    await sleep(30)
    point('pointerdown', 250, 160)
    point('pointermove', 350, 160)
    point('pointerup', 350, 160)
    await sleep(40)
    await pendingEdit
    check(current()?.mode === 'Black' && !!current().mask, 'brush uses chosen method')
    await edit('remove')
    setTool('rect')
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
    if (previousHistory === null) localStorage.removeItem(historyKey)
    else localStorage.setItem(historyKey, previousHistory)
    if (saved === null) localStorage.removeItem('studio-v1')
    else localStorage.setItem('studio-v1', saved)
    await rpc('check', report)
    await sleep(200)
    await rpc('finish')
  }
})()
