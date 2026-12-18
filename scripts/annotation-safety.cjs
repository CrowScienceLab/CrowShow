const assert = require('node:assert/strict');
const fs = require('node:fs');
const ts = require('typescript');

function load(path, deps = {}) {
  const exports = {};
  const { outputText } = ts.transpileModule(fs.readFileSync(path, 'utf8'), {
    compilerOptions: { module: ts.ModuleKind.CommonJS, target: ts.ScriptTarget.ES2022 },
  });
  new Function('exports', 'require', 'indexedDB', outputText)(exports, name => deps[name], {});
  return exports;
}

async function main() {
  const stroke = { id: 'a', tool: 'pen', color: '#000000', width: 3, points: [{x:0,y:0}] };
  const saved = { 1: [stroke] };
  const damaged = { ...saved, 2: [{ ...stroke, points: [] }] };
  const writes = [];
  const { AnnotationStore } = load('src/annotations/annotationStore.ts', {
    '../utils/projectValidation': load('src/utils/projectValidation.ts'),
    '../utils/inkStorage': {
      loadInk: async key => {
        if (key === 'annotations/unreadable') throw Error('read failed');
        return key === 'annotations/damaged' ? damaged : saved;
      },
      queueInk: (key, value) => writes.push({ key, value }),
    },
  });
  const store = new AnnotationStore();
  store.activateDocument('first', await store.readDocument('first'));
  await assert.rejects(store.readDocument('damaged'), /저장된 필기/);
  await assert.rejects(store.readDocument('unreadable'), /저장된 필기/);
  assert.deepEqual(store.getSnapshot(), saved);
  const audience = new AnnotationStore(false);
  audience.activateDocument('first', {});
  audience.setAllAnnotations(saved);
  assert.equal(writes.length, 0);
  store.replaceSlide(2, [stroke]);
  assert.equal(writes.length, 1);
  assert.equal(writes[0].key, 'annotations/first');
  assert.deepEqual(writes[0].value[1], [stroke]);
  console.log('PASS invalid ink and read failures preserve active document, audience never writes');
}
main().catch(error => { console.error(error); process.exitCode = 1; });
