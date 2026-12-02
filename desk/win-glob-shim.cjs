// Build-time Windows shim for Frappe's esbuild tooling.
// fast-glob only understands forward-slash patterns, but Frappe's scripts pass
// path.resolve() output (backslashes on Windows). Normalize every pattern and
// cwd handed to fast-glob; nothing else changes. Loaded via NODE_OPTIONS
// --require when building the vendored Desk on Windows.
const Module = require("module");

const orig_load = Module._load;
let wrapped;

Module._load = function (request) {
	if (request === "fast-glob") {
		if (!wrapped) wrapped = wrap(orig_load.apply(this, arguments));
		return wrapped;
	}
	return orig_load.apply(this, arguments);
};

const norm = (p) => (typeof p === "string" ? p.replace(/\\/g, "/") : p);

function wrap(fg) {
	const normalize_args = (source, opts) => {
		if (Array.isArray(source)) source = source.map(norm);
		else source = norm(source);
		if (opts && typeof opts.cwd === "string") opts = { ...opts, cwd: norm(opts.cwd) };
		return [source, opts];
	};

	const callable = (...args) => fg(...normalize_args(...args));

	for (const key of Object.keys(fg)) {
		callable[key] =
			typeof fg[key] === "function"
				? (...args) => fg[key](...normalize_args(...args))
				: fg[key];
	}
	for (const key of ["sync", "async", "stream", "generateTasks", "isDynamicPattern", "escapePath", "convertPathToPattern"]) {
		if (typeof fg[key] === "function") {
			callable[key] = (...args) => fg[key](...normalize_args(...args));
		}
	}
	for (const key of ["default", "globSync", "glob", "globStream"]) {
		if (fg[key] !== undefined) callable[key] = fg[key];
	}
	return callable;
}
