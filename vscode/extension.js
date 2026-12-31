const vscode = require('vscode');
const { execFile } = require('child_process');

function activate(context) {
  const output = vscode.window.createOutputChannel('FlexFoz');
  const problems = vscode.languages.createDiagnosticCollection('flexfoz');

  // execFile tanpa shell: nama fail tidak boleh menyuntik arahan.
  const exec = (mode, doc, done) => {
    const bin = vscode.workspace.getConfiguration('flexfoz').get('path');
    execFile(bin, [mode, doc.uri.fsPath], { timeout: 30000, maxBuffer: 2e6 }, done);
  };

  const check = doc => {
    if (doc.languageId !== 'flexfoz' || doc.uri.scheme !== 'file') return;
    exec('check', doc, (error, _out, stderr) => {
      const found = /line (\d+): (.*)/.exec(stderr || '');
      if (!error || !found) return problems.delete(doc.uri);
      const line = Math.min(Math.max(Number(found[1]) - 1, 0), doc.lineCount - 1);
      problems.set(doc.uri, [new vscode.Diagnostic(doc.lineAt(line).range, found[2])]);
    });
  };

  const run = async () => {
    const doc = vscode.window.activeTextEditor?.document;
    if (!doc || doc.languageId !== 'flexfoz' || doc.uri.scheme !== 'file') return;
    await doc.save();
    exec('run', doc, (error, stdout, stderr) => {
      output.clear();
      output.append(stdout + stderr);
      if (error && !stderr) output.append(error.message);
      output.show(true);
    });
  };

  context.subscriptions.push(output, problems,
    vscode.commands.registerCommand('flexfoz.run', run),
    vscode.workspace.onDidSaveTextDocument(check),
    vscode.workspace.onDidOpenTextDocument(check));
  vscode.workspace.textDocuments.forEach(check);
}

module.exports = { activate };
