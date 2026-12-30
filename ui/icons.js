const paths = {
  history: 'M3 11a9 9 0 1 1 2 7M3 4v7h7M12 7v5l4 2',
  search: 'M17 10a7 7 0 1 1-14 0 7 7 0 1 1 14 0Zm-2 5 6 6',
  pin: 'm14 3 7 7-3 1-4 5v4L4 10h4l5-4zM9 15l-6 6',
  mosaic: 'M3 3h7v7H3zM14 3h7v7h-7zM3 14h7v7H3zM14 14h7v7h-7z',
  blackout: 'M3 5h18v14H3zM6 9h12M6 12h12M6 15h12',
  project: 'M3 5h7l2 3h9v12H3zM8 13h8M8 16h5',
  down: 'm6 9 6 6 6-6',
  save: 'M4 3h13l4 4v14H3V3h1Zm3 0v6h9V3M7 21v-8h10v8',
  tracking: 'M3 9V4h5m8 0h5v5M3 15v5h5m8 0h5v-5M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0',
  diamond: 'm12 3 9 9-9 9-9-9z',
  route:
    'M7 17a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0ZM22 7a2.5 2.5 0 1 1-5 0 2.5 2.5 0 1 1 5 0ZM7 17h3a3 3 0 0 0 0-6 2 2 0 0 1 0-4h7',
  back: 'm15 5-7 7 7 7',
  forward: 'm9 5 7 7-7 7',
  minus: 'M5 12h14',
  reset: 'M3 5v6h6M3 10a9 9 0 1 1 2 9',

  video: 'M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z M10 9l5 3-5 3z',
  layers: 'M12 3 2 8l10 5 10-5zM2 12l10 5 10-5M2 16l10 5 10-5',
  lang: 'M2 5h12M8 3v2m3 0Q10 13 3 16M5 9q2 4 6 6m1 6 5-13 5 13m-8-5h6',
  palette:
    'M12 2a10 10 0 1 0 0 20c5 0-1-7 4-7h2q4 0 4-4a10 10 0 0 0-10-9Z M7 10a.8.8 0 1 0 .01 0 M11 6a.8.8 0 1 0 .01 0 M16 7a.8.8 0 1 0 .01 0 M6 15a.8.8 0 1 0 .01 0',
  folder: 'M2 19V5q0-1 1-1h6l2 3h8q2 0 2 2v2M2 19l3-8h17l-3 9H3z',
  export: 'M12 15V3m-5 5 5-5 5 5M4 13v6q0 2 2 2h12q2 0 2-2v-6',
  rect: 'M8 4H4v4m0 3v2m0 3v4h4m3 0h2m3 0h4v-4m0-3v-2m0-3V4h-4m-3 0h-2',
  brush: 'M10 14 19 3q3-1 2 2L10 16M9 14c-6-2-4 5-7 6 6 2 11-1 7-6Z',
  erase: 'M3 13 13 3q1-1 2 0l6 6q1 1 0 2l-9 10H9l-6-6q-1-1 0-2ZM7 9l9 8m-5 4h10',
  undo: 'M8 5 3 10l5 5M3 10h11a6 6 0 0 1 6 6v3',
  redo: 'm16 5 5 5-5 5m5-5H10a6 6 0 0 0-6 6v3',
  plus: 'M12 5v14m-7-7h14',
  x: 'm6 6 12 12M6 18 18 6',
  play: 'M7 4v16l13-8Z',
  pause: 'M8 5v14m8-14v14',
  prev: 'M5 5v14M19 5 8 12l11 7Z',
  next: 'M19 5v14M5 5l11 7-11 7Z',
  fit: 'M3 9V4h5m8 0h5v5M3 15v5h5m8 0h5v-5',
  sun: 'M17 12a5 5 0 1 1-10 0 5 5 0 0 1 10 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1 1m12 12 1 1M5 19l1-1M18 6l1-1',
  moon: 'M21 14A9 9 0 0 1 10 3a9.3 9.3 0 1 0 11 11Z',
  desktop: 'M3 4h18v13H3zM12 17v4m-4 0h8',
  magic: 'M10 4q0 8 8 8-8 0-8 9 0-9-8-9 8 0 8-8Zm9-2v6m-3-3h6m-3 11v5m-2.5-2.5h5',
  compare: 'M12 2v20M9 5H4v14h5m6 0h5V5h-5M3 12h6m6 0h6',
  shield: 'M12 2 4 5v6q0 7 8 11 8-4 8-11V5ZM8 12l3 3 5-6',
  eye: 'M2 12Q12-3 22 12 12 27 2 12Zm13 0a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
  hidden: 'm3 3 18 18M2 12q3-5 5-5m3-2q7-2 12 7l-3 4m-3 2Q8 21 2 12',
  copy: 'M8 8h12v13H8zM4 16V3h12',
  trash: 'M3 6h18M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7m4-7v7',
  check: 'm5 12 5 5L20 6',
  clock: 'M21 12a9 9 0 1 1-18 0 9 9 0 1 1 18 0M12 7v5l4 2',
}
function icon(name) {
  return (
    '<svg class="ico" aria-hidden="true" viewBox="0 0 24 24" fill="' +
    (name === 'play' ? 'currentColor' : 'none') +
    '" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="' +
    paths[name] +
    '"/></svg>'
  )
}
