import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const root = new URL('../src/webui/composeApp/src/wasmJsMain/kotlin/lickt/', import.meta.url);
const source = (name) => readFileSync(new URL(name, root), 'utf8');
const localeRoot = new URL('../src/webroot/assets/lang/', import.meta.url);

test('shell uses centered phone width and floating icon navigation', () => {
  const app = source('App.kt');
  assert.ok(/widthIn\(max = 620\.dp\)/.test(app), 'shell is centered at the original maximum width');
  assert.ok(/FloatingNavigation/.test(app), 'shell uses the floating navigation component');
  assert.ok(/contentDescription = label/.test(app), 'navigation icons have accessible names');
  assert.ok(/state\.t\("navHome"\)/.test(app), 'navigation label comes from the locale');
  assert.ok(!/NavigationBarDisplayMode\.IconAndText/.test(app), 'navigation is icon only');
});

test('shared cards match original HTML metrics and device rows stack label/value', () => {
  const shared = source('UiComponents.kt');
  assert.ok(/cornerRadius = 16\.dp/.test(shared), 'cards use the original corner radius');
  assert.ok(/padding\(horizontal = 16\.dp/.test(shared), 'cards use the original side margin');
  assert.ok(/vertical = 6\.dp/.test(shared), 'cards have compact vertical spacing');
  assert.ok(/fun DeviceRow[\s\S]*?Column\(/.test(shared), 'device values stack beneath their labels');
});

test('theme preserves system light and dark modes with the original accent', () => {
  const theme = source('Theme.kt');
  assert.ok(/systemDark -> ColorSchemeMode\.Dark/.test(theme), 'dark system mode remains supported');
  assert.ok(/else -> ColorSchemeMode\.Light/.test(theme), 'light system mode remains supported');
  assert.ok(/Color\(0xFF277AF7\)/.test(theme), 'primary accent matches the original blue');
});

test('home follows the original banner, device, log, and support hierarchy', () => {
  const home = source('HomeScreen.kt');
  assert.ok(!/StatusCard/.test(home), 'status appears inside the banner');
  assert.ok(!/setSectionDev|DEV_GITHUB_URL|DEV_TELEGRAM_URL/.test(home), 'developer links are not on Home');
  assert.ok(/DeviceRow\(state\.t\("infoVersionTitle"\)/.test(home), 'device information is grouped as preference rows');
  assert.ok(home.indexOf('saveLogTitle') < home.indexOf('supportTitle'), 'Log appears before Support');
  assert.ok(/!state\.hostReady/.test(home) && /state\.homeError/.test(home) && /state\.homeLoading/.test(home), 'host, error, and loading guards remain');
});

test('home banner shows status and PID only after device data loads', () => {
  const home = source('HomeScreen.kt');
  assert.ok(/height\(150\.dp\)/.test(home), 'banner matches the original 150dp height');
  assert.ok(/RoundedCornerShape\(16\.dp\)/.test(home), 'banner matches the original card corners');
  assert.ok(/if \(dataReady\)[\s\S]*?state\.pid/.test(home), 'PID is hidden until loaded device data is ready');
  assert.ok(/state\.t\("loadingDeviceInfo"\)/.test(home), 'loading state is localized in the banner');
});

test('apps search and results use the original standalone search and continuous list', () => {
  const apps = source('AppsScreen.kt');
  assert.ok(/heightIn\(min = 45\.dp\)/.test(apps), 'search meets the original minimum height');
  assert.ok(/queryState\.edit \{ replace\(0, length, ""\) \}/.test(apps), 'search has a clear action');
  assert.ok(/LazyColumn/.test(apps), 'results stay lazy');
  assert.ok(/clip\(RoundedCornerShape\(16\.dp\)\)[\s\S]*?surfaceContainer/.test(apps), 'one rounded surface contains the list');
  assert.ok(/itemsIndexed\(filtered, key = \{ _, entry -> entry\.packageName \}\)/.test(apps), 'rows keep stable package keys');
  assert.ok(/lowercase\(\)\.contains\(q\)/.test(apps), 'name and package filtering stays case-insensitive');
  assert.ok(!/PrefCard\(backdrop, state\.blur\)/.test(apps), 'each row is not an individual card');
});

test('app settings are a full-screen page with shared artwork and grouped preferences', () => {
  const app = source('App.kt');
  const detail = source('AppSettingsDialog.kt');
  assert.ok(/if \(editingEntry == null\)/.test(app), 'tab navigation hides while app detail is open');
  assert.ok(/AppSettingsScreen\(state, editingEntry, backdrop\)/.test(app), 'shell routes to the full-screen detail');
  assert.ok(/fun AppSettingsScreen\(/.test(detail), 'detail is a page, not a dialog');
  assert.ok(!/OverlayDialog/.test(detail), 'app detail does not use an overlay dialog');
  assert.ok(/state\.editingPkg = null/.test(detail), 'back action clears the selected package');
  assert.ok(/AppArtwork\(entry\.packageName, entry\.label, 68\.dp\)/.test(detail), 'hero reuses app artwork at 68dp');
  assert.ok(/state\.t\("asSectionApp"\)/.test(detail) && /state\.t\("asSectionPref"\)/.test(detail), 'Application and Preferences sections stay localized');
  assert.ok(detail.indexOf('asCustomConfig') < detail.indexOf('aggMode'), 'Preferences begins with Custom Config');
  assert.ok(/saveEntry\(state, updated\)/.test(detail), 'settings continue through success-only state updates');
  assert.ok(/conf\.zone != "1"/.test(detail), 'policy remains conditional on spoof mode');
});

test('settings follow the original section order and put banner controls in Appearance', () => {
  const settings = source('SettingsScreen.kt');
  const order = ['thermalConfig', 'setSectionAppearance', 'setSectionGeneral', 'setSectionDev']
    .map((key) => settings.indexOf(`state.t("${key}")`));
  assert.ok(order.every((index) => index >= 0), 'all original settings sections exist');
  assert.ok(order.every((index, position) => position === 0 || order[position - 1] < index), 'sections keep the original order');
  assert.ok(!/setSectionBanner|BannerCard/.test(settings), 'banner has no separate section or preview card');
  assert.ok(settings.indexOf('setBannerChange') < settings.indexOf('setMonet'), 'banner actions precede Monet');
  assert.ok(/state\.t\("navSettings"\)[\s\S]*?fontSize = 32\.sp/.test(settings), 'Settings has the original large page title');
});

test('Settings contains the original developer profile and paired external actions', () => {
  const settings = source('SettingsScreen.kt');
  assert.ok(/assets\/shit\.jpg/.test(settings), 'developer avatar uses the original asset with a fallback');
  assert.match(settings, /import androidx\.compose\.foundation\.background/);
  assert.ok(/@fuckyoustan/.test(settings) && /state\.t\("devDescFull"\)/.test(settings), 'developer identity and role are localized');
  assert.ok(/DEV_GITHUB_URL/.test(settings) && /DEV_TELEGRAM_URL/.test(settings), 'developer buttons keep their existing URLs');
  assert.ok(/Row\([\s\S]*?DEV_GITHUB_URL[\s\S]*?DEV_TELEGRAM_URL/.test(settings), 'GitHub and Telegram actions are side by side');
});

test('blur copy and all locale catalogs stay aligned', () => {
  const settings = source('SettingsScreen.kt');
  const lang = source('Lang.kt');
  assert.ok(/state\.t\("setBlurDesc"\)/.test(settings), 'blur description remains localized');
  assert.ok(/header and navigation/i.test(lang), 'blur copy describes the visible blur surfaces');
  const catalogs = ['en', 'id', 'ja', 'jv'].map((locale) => JSON.parse(readFileSync(new URL(`${locale}.json`, localeRoot), 'utf8')));
  const keys = Object.keys(catalogs[0]).sort();
  for (const catalog of catalogs) {
    assert.deepEqual(Object.keys(catalog).sort(), keys, 'locale key sets match');
    assert.ok(catalog.setSectionDev && catalog.devDescFull && catalog.clearSearch, 'required Settings and search translations exist');
    assert.ok(catalog.setBlurDesc, 'every locale includes blur guidance');
  }
});
