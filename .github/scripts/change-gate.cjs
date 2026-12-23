// Decides which expensive Tests jobs a pull_request run needs from the files
// it changes. Push and merge_group runs skip this job and run everything.

const LEGS = ['e2e', 'core-rest', 'bare-core'];
// The compare API lists at most 300 files.
const FILE_LIMIT = 300;

// No Rust code, test or build script reads these.
const isDocs = path => path.startsWith('docs/') || path.endsWith('.md');
// Workflow and action edits change how every job runs.
const isCi = path => path.startsWith('.github/');

function classify(paths) {
  const code = paths.some(p => isCi(p) || !isDocs(p));
  return { code, legs: code ? LEGS : [] };
}

module.exports = async function changeGate({ github, context, core }) {
  const pr = context.payload.pull_request;
  const set = ({ code, legs }, reason) => {
    core.notice(`Tests: ${reason}; Cargo legs: ${legs.join(', ') || 'none'}.`);
    core.setOutput('code', String(code));
    core.setOutput('legs', JSON.stringify(legs));
    core.setOutput('skipped_legs', JSON.stringify(LEGS.filter(leg => !legs.includes(leg))));
  };
  // The event's own revisions, so a re-run classifies the commit it tests.
  const { data: diff } = await github.rest.repos.compareCommitsWithBasehead({
    ...context.repo, basehead: `${pr.base.sha}...${pr.head.sha}`,
  });
  if (diff.files.length >= FILE_LIMIT) {
    return set({ code: true, legs: LEGS }, 'diff too large to inspect');
  }
  const paths = diff.files.flatMap(f => [f.filename, f.previous_filename].filter(Boolean));
  return set(classify(paths), `${diff.files.length} changed files`);
};
