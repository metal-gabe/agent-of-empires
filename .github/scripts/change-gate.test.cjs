const { test } = require('node:test');
const assert = require('node:assert/strict');
const gate = require('./change-gate.cjs');

async function decide({ files = [] } = {}) {
  const outputs = {};
  const payload = { pull_request: { base: { sha: 'b' }, head: { sha: 'h' } } };
  const github = {
    rest: {
      repos: {
        compareCommitsWithBasehead: async ({ basehead }) => {
          assert.equal(basehead, 'b...h');
          return { data: { files: files.map(f => (typeof f === 'string' ? { filename: f } : f)) } };
        },
      },
    },
  };
  const core = { notice: () => {}, setOutput: (k, v) => { outputs[k] = v; } };
  await gate({ github, context: { repo: {}, payload }, core });
  return outputs;
}

const ALL = '["e2e","core-rest","bare-core"]';

test('changed paths pick the jobs', async () => {
  const cases = [
    ['docs only', ['docs/a.md', 'README.md'], '[]', 'false'],
    ['fake ACP agent', ['tests/fixtures/fakeAcpAgent.mjs'], ALL, 'true'],
    ['adapter', ['acp-worker/adapters/pi-acp/package.json'], ALL, 'true'],
    ['Rust only', ['src/a.rs'], ALL, 'true'],
    ['workflow edit', ['.github/workflows/tests.yml'], ALL, 'true'],
    ['workflow doc', ['.github/a.md'], ALL, 'true'],
    ['rename into docs', [{ filename: 'docs/a.md', previous_filename: 'src/a.rs' }], ALL, 'true'],
  ];
  for (const [name, files, legs, code] of cases) {
    const out = await decide({ files });
    assert.deepEqual([out.legs, out.code], [legs, code], name);
    const skipped = JSON.parse(out.skipped_legs);
    assert.deepEqual([...JSON.parse(legs), ...skipped].sort(), JSON.parse(ALL).sort(), `${name}: legs partition`);
  }
});

test('a diff too large to list runs everything', async () => {
  const files = Array.from({ length: 300 }, (_, i) => `docs/${i}.md`);
  const out = await decide({ files });
  assert.deepEqual([out.legs, out.code], [ALL, 'true']);
});
