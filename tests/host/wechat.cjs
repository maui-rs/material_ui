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
const example = path.join(root, 'example')

async function waitForFrame(predicate) {
  const deadline = Date.now() + 3000
  while (!predicate()) {
    assert.ok(Date.now() < deadline, 'Timed out waiting for a rendered frame')
    await new Promise(resolve => setTimeout(resolve, 16))
  }
}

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

test('WeChat gallery keeps component state when switching screens', async (t) => {
  const { page, find, activate } = await loadPage(t, example)
  // Closing a modal resolves its result before its exit has finished.
  const waitForLabel = label => waitForFrame(() => page.data.semantics.some(n => n.label === label))
  // Scroll the icon buttons into the viewport before invoking a native action.
  const touch = (y) => ({ changedTouches: [{ identifier: 1, x: 156, y }] })
  page.onMauiStart(touch(500))
  page.onMauiMove(touch(360))
  page.onMauiMove(touch(200))
  page.onMauiEnd(touch(200))
  assert.ok(find('Favorite').y < find('Components').y)
  assert.equal(find('Favorite').checked, true)
  activate('Favorite')
  assert.equal(find('Favorite').checked, false)
  activate('Color')
  find('Color scheme')
  assert.ok(!page.data.semantics.some((n) => n.label === 'Favorite'))
  activate('Components')
  assert.equal(find('Favorite').checked, false)

  activate('Jump to group')
  activate('Containment')
  activate('Show bottom sheet')
  // Wait for the moving sheet to reach its first stop before starting a drag.
  await waitForFrame(() => find('Photo').y < 415)
  const grip = find('Photo').y - 14
  page.onMauiStart(touch(grip))
  for (let i = 1; i <= 8; ++i) page.onMauiMove(touch(grip + i * 25))
  page.onMauiEnd(touch(grip + 200))
  await waitForFrame(() => !page.data.semantics.some(n => n.label === 'Add to project' && n.role === 'dialog'))

  activate('Jump to group')
  activate('Selection')
  page.onMauiStart(touch(494))
  page.onMauiMove(touch(370))
  page.onMauiMove(touch(200))
  page.onMauiEnd(touch(200))
  activate('Feb 29 – Mar 5')
  activate('2028-03-04')
  assert.equal(find('OK').disabled, true)
  activate('2028-03-11')
  assert.equal(find('OK').disabled, false)
  activate('OK')
  await waitForLabel('Mar 4 – Mar 11')
  activate('Feb 29, 2028')
  activate('Enter date')
  const field = page.data.semantics.find(n => n.role === 'textbox' && n.label === 'Enter date')
  page.onMauiAction({ currentTarget: { dataset: { node: field.id } } })
  const currentTarget = { dataset: { session: page.data.editors[0].session } }
  page.onMauiEdit({ currentTarget, detail: { value: '2027-02-29' } })
  assert.equal(find('OK').disabled, true)
  page.onMauiEdit({ currentTarget, detail: { value: '2028-03-30' } })
  assert.equal(find('OK').disabled, false)
  activate('OK')
  await waitForLabel('March 2028')
  activate('OK')
  await waitForLabel('Mar 30, 2028')

  activate('Jump to group')
  activate('Navigation')
  const swipe = (y) => ({ changedTouches: [{ identifier: 1, x: 296, y }] })
  for (let i = 0; i < 2; i++) {
    page.onMauiStart(swipe(554))
    page.onMauiMove(swipe(330))
    page.onMauiMove(swipe(110))
    page.onMauiEnd(swipe(80))
  }
  activate('Search colors')
  const search = () => page.data.semantics.find(n => n.role === 'textbox' && n.label === 'Search colors')
  assert.equal(find('Indigo').role, 'option')
  page.onMauiAction({ currentTarget: { dataset: { node: search().id } } })
  page.onMauiEdit({
    currentTarget: { dataset: { session: page.data.editors[0].session } },
    detail: { value: 'bl' },
  })
  activate('Blue')
  await waitForLabel('Gallery')
  activate('Search colors')
  assert.equal(search().value, 'Blue')
  activate('Clear')
  assert.deepEqual(page.data.semantics.filter(n => n.role === 'option').map(n => n.label), ['Blue', 'Indigo'])
  activate('Close')
  await waitForLabel('Gallery')
  activate('Search colors')
  assert.equal(search().value, 'Blue')
  activate('Close')
})

test('WeChat controls, form validation and accessibility', async (t) => {
  fs.mkdirSync(target, { recursive: true })
  const app = fs.mkdtempSync(path.join(target, 'wechat-'))
  t.after(() => fs.rmSync(app, { recursive: true, force: true }))
  // Use the gallery's platform and locked SDK, regardless of how the CLI was installed.
  for (const file of ['Cargo.lock', 'build.rs', 'assets', 'platforms/mp-wechat', 'src/lib.rs', 'src/main.rs']) {
    fs.cpSync(path.join(example, file), path.join(app, file), { recursive: true })
  }
  const manifest = fs.readFileSync(path.join(example, 'Cargo.toml'), 'utf8')
  fs.writeFileSync(path.join(app, 'Cargo.toml'), manifest.replace('path = ".."', 'path = "../.."'))
  fs.copyFileSync(path.join(__dirname, 'ui.rs'), path.join(app, 'src/ui.rs'))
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
