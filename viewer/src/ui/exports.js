// Export: every format in one place, each with what it is for.

import { $, el } from './dom.js'

const FORMATS = [
  ['glb', 'GLB', 'Meshes and materials, for game engines', 'glb'],
  ['obj', 'OBJ', 'Meshes, for modelling', 'obj'],
  ['usda', 'USD', 'For film and Omniverse', 'usda', 6],
  ['stl', 'STL', 'One solid, for 3D printing', 'stl', 5],
  ['ifc', 'IFC 4', 'Spaces and elements, for BIM', 'ifc'],
  ['dxf', 'DXF', 'Plan drawings, for CAD', 'dxf', 4, true],
  ['gbxml', 'gbXML', 'Surfaces, for energy analysis', 'xml', 7, true],
  ['cityjson', 'CityJSON', 'Buildings on a terrain, for GIS', 'city.json', 8, true],
  ['rooms', 'Room schedule', 'Every room with its area, CSV', 'rooms.csv', 9, true],
  ['bill', 'Quantities', 'Material by volume and area, CSV', 'quantities.csv', 10],
  ['structure', 'Structure', 'Floors, walls, columns and footings with sizes, CSV', 'structure.csv', 13, true],
  ['services', 'Services', 'Use, fresh air, fixtures and insulation, CSV', 'services.csv', 14, true],
  ['report', 'Report', 'The design with its rules, to print', 'report.html', 11],
  ['svg', 'Floor plan', 'The storey you are reading, SVG', 'svg', null, true],
  ['png', 'Picture', 'What the view shows now, PNG', 'png'],
]

export function initExport(app) {
  const rows = FORMATS.map(([id, name, what, ext, file, needsRooms]) => {
    const save = el('button', {
      type: 'button',
      onclick: async () => {
        save.disabled = true
        const was = save.textContent
        save.textContent = 'Saving…'
        try {
          const data = file
            ? await app.ask('file', file)
            : id === 'glb'
              ? await app.stage.glb()
              : id === 'obj'
                ? await app.ask('obj')
                : id === 'ifc'
                  ? await app.ask('ifc')
                  : id === 'svg'
                    ? await app.ask('plan', app.inside.storeyAt())
                    : await app.stage.picture()
          const a = el('a', { href: URL.createObjectURL(new Blob([data])), download: `${app.spec.kind}-${app.spec.seed}.${ext}` })
          a.click()
          setTimeout(() => URL.revokeObjectURL(a.href), 5000)
          app.say(`Saved ${a.download}.`)
        } catch (e) {
          app.say(`${name} could not be written (${e.message}).`)
        }
        save.textContent = was
        save.disabled = false
      },
    }, 'Save')
    return { id, needsRooms, save, node: el('div', { className: 'format' }, el('b', {}, name), el('span', {}, what), save) }
  })
  $('#formats').replaceChildren(...rows.map(r => r.node))

  return {
    draw() {
      const roomy = !!app.model?.spaces.length
      for (const r of rows) {
        r.save.disabled = r.needsRooms && !roomy
        r.node.title = r.save.disabled ? 'This one needs rooms, and the engine found none here.' : ''
      }
    },
  }
}
