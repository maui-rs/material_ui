// Exercise the generated page and Wasm module through WeChat's page events.
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const { randomBytes } = require('node:crypto')
const fs = require('node:fs')
const path = require('node:path')
const test = require('node:test')
const { brotliDecompressSync } = require('node:zlib')

const root = path.resolve(__dirname, '../..')
const target = path.join(root, 'target')

async function loadPage(t, app) {
  execFileSync('maui', ['build', 'mp-wechat'], {
    cwd: app,
    stdio: 'inherit',
    env: { CARGO_TARGET_DIR: target, ...process.env },
  })

  const bundle = path.join(app, 'build/mp-wechat')
  let page
  global.Page = (definition) => {
    page = {
      ...definition,
      setData(patch, done) {
        Object.assign(this.data, patch)
        done?.()
      },
    }
  }
  global.wx = {
    getAppBaseInfo: () => ({ SDKVersion: '3.7.1' }),
    getWindowInfo: () => ({ windowWidth: 360, windowHeight: 640, pixelRatio: 2 }),
    getRandomValues: ({ length, success }) => success({ randomValues: randomBytes(length) }),
  }
  global.WXWebAssembly = {
    instantiate(file, imports) {
      assert.match(file, /^maui\/app\.wasm(?:\.br)?$/)
      const bytes = fs.readFileSync(path.join(bundle, file))
      return WebAssembly.instantiate(file.endsWith('.br') ? brotliDecompressSync(bytes) : bytes, imports)
    },
  }
  require(path.join(bundle, 'pages/index/index.js'))
  await page.onLoad({})
  t.after(() => page.onUnload())
  assert.ok(!page.data.mauiError, page.data.mauiError)

  const find = (label) => {
    const node = page.data.semantics.find((n) => n.label === label)
    assert(node, 'Missing accessible control ' + label)
    return node
  }
  const activate = (label) =>
    page.onMauiAction({ currentTarget: { dataset: { node: find(label).id } } })
  return { page, find, activate }
}

test('WeChat gallery keeps edits when switching tabs', async (t) => {
  const { page, find, activate } = await loadPage(t, path.join(root, 'example'))
  assert.equal(find('Event name').value, 'Design review')
  assert.equal(find('Reminders').checked, true)
  activate('Reminders')
  assert.equal(find('Reminders').checked, false)
  activate('Schedule')
  assert.ok(!page.data.semantics.some((n) => n.label === 'Event name'))
  activate('Details')
  assert.equal(find('Reminders').checked, false)
})

test('WeChat controls, form validation and accessibility', async (t) => {
  fs.mkdirSync(target, { recursive: true })
  const temp = fs.mkdtempSync(path.join(target, 'wechat-'))
  t.after(() => fs.rmSync(temp, { recursive: true, force: true }))
  const app = path.join(temp, 'signup')
  execFileSync('maui', ['new', app, '--platforms=mp-wechat'], { cwd: root, stdio: 'inherit' })
  fs.copyFileSync(path.join(__dirname, 'ui.rs'), path.join(app, 'src/ui.rs'))
  fs.appendFileSync(path.join(app, 'Cargo.toml'), '\n[dependencies.material_ui]\npath = "../../.."\n')
  const { page, find, activate } = await loadPage(t, app)
  assert.equal(find('Signup').role, 'form')
  assert.equal(find('Name').parent, find('Signup').id)
  assert.equal(find('Mixed').mixed, true)
  assert.equal(find('Enabled').checked, false)
  activate('Enabled')
  assert.equal(find('Enabled').checked, true)
  activate('Join')
  assert.equal(find('Name').invalid, true)
  assert.equal(find('Name').description, 'Required')
  assert.equal(find('Name').focused, true)
  const currentTarget = { dataset: { session: page.data.editors[0].session } }
  page.onMauiEdit({ currentTarget, detail: { value: '中文🐬' } })
  assert.equal(find('Name').value, '中文🐬')
  assert.equal(find('Name').invalid, false)
  assert.equal(find('Name').description, '')
  assert.deepEqual(find('Level').range, [0, 0, 10])
  page.onMauiBlur({ currentTarget })
  assert.equal(find('Slides').value, '1 / 3')
  const button = page.data.semantics.find((n) => n.role === 'button' && !n.disabled && n.label !== 'Join')
  assert.ok(button, 'Missing carousel button')
  activate(button.label)
  assert.equal(find('Slides').value, '2 / 3')
})
