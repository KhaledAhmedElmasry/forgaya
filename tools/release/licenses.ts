import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { argv } from 'node:process';
import { pathToFileURL } from 'node:url';

/** Something made by others that is inside the app. */
type Part = {
  name: string;
  version: string;
  /** As its maker wrote it, such as `MIT OR Apache-2.0`. */
  license: string;
  texts: string[];
};

const INTRODUCTION = `Forgaya is made with the parts below. They belong to their makers, and each
keeps its own license.
`;

/** Puts the licenses in one text. Parts with the very same words share them. */
export function toNotices(parts: Part[]) {
  const byText = new Map<string, Part[]>();
  for (const part of parts) {
    const text = part.texts.map(tidy).join('\n\n') || withoutText(part);
    byText.set(text, [...(byText.get(text) ?? []), part]);
  }

  const chapters = [...byText].map(([text, parts]) => {
    const names = parts
      .map(({ name, version, license }) => `${name} ${version} (${license})`)
      .sort();
    return `${names.join('\n')}\n\n${text}\n`;
  });
  return [INTRODUCTION, ...chapters.sort()].join(`\n${'='.repeat(72)}\n\n`);
}

const tidy = (text: string) => text.replaceAll('\r\n', '\n').trim();

function withoutText({ license }: Part) {
  const names = license.split(/\s*(?:\/|\bOR\b|\bAND\b|[()])\s*/).filter(Boolean);
  const links = names.map((name) => `https://spdx.org/licenses/${name}.html`);
  return `Its files hold no text of the license. The words are at:\n${links.join('\n')}`;
}

type CargoPackage = {
  id: string;
  name: string;
  version: string;
  license: string | null;
  manifest_path: string;
  /** Empty for the packages of this repository. */
  source: string | null;
};
type CargoNode = {
  id: string;
  deps: { pkg: string; dep_kinds: { kind: string | null }[] }[];
};

/** The Rust libraries that end up in the app on Windows. */
function rustParts(): Part[] {
  const words = ['metadata', '--format-version=1', '--locked'];
  const all = JSON.parse(
    execFileSync('cargo', [...words, '--filter-platform=x86_64-pc-windows-msvc'], {
      encoding: 'utf8',
      maxBuffer: 256 * 1024 * 1024,
    }),
  ) as { packages: CargoPackage[]; resolve: { nodes: CargoNode[] } };
  const packages = new Map(all.packages.map((one) => [one.id, one]));
  const nodes = new Map(all.resolve.nodes.map((one) => [one.id, one]));

  const found = new Set<string>();
  const toLookAt = all.packages.filter(({ name }) => name === 'forgaya');
  for (const { id } of toLookAt) {
    for (const { pkg, dep_kinds } of nodes.get(id)?.deps ?? []) {
      const one = packages.get(pkg);
      // What only builds or tests the app is not in it.
      if (one && !found.has(pkg) && dep_kinds.some(({ kind }) => kind === null)) {
        found.add(pkg);
        toLookAt.push(one);
      }
    }
  }
  return toLookAt
    .filter(({ source }) => source !== null)
    .map(({ name, version, license, manifest_path }) => ({
      name,
      version,
      license: license ?? 'see below',
      texts: textsIn(dirname(manifest_path), license ?? ''),
    }));
}

type NodePackage = { name: string; versions: string[]; paths: string[]; license: string };

/** The libraries and the fonts of the screens. */
function screenParts(): Part[] {
  const all = JSON.parse(
    // On Windows, pnpm is a script that only a shell can start.
    execFileSync('pnpm licenses list --prod --json', { encoding: 'utf8', shell: true }),
  ) as Record<string, NodePackage[]>;
  return Object.values(all)
    .flat()
    .filter(({ name }) => !name.startsWith('@types/') && !isCompiler(name))
    .map(({ name, versions, paths, license }) => ({
      name,
      version: versions.join(', '),
      license,
      texts: paths.slice(0, 1).flatMap((path) => textsIn(path, license)),
    }));
}

/** It checks the code of the screens, and is not in them. */
const isCompiler = (name: string) =>
  name === 'typescript' || name.startsWith('@typescript/');

const textsIn = (folder: string, license: string) =>
  chooseFiles(
    readdirSync(folder, { withFileTypes: true })
      .filter((file) => file.isFile())
      .map((file) => file.name),
    license,
  ).map((name) => readFileSync(join(folder, name), 'utf8'));

/**
 * The files with the words of a license. Many parts let everyone choose one of several, and
 * then the short MIT is ours.
 */
export function chooseFiles(names: string[], license: string) {
  const all = names.filter((name) => /^(licen[cs]e|copying|notice)/i.test(name)).sort();
  const mit = all.filter((name) => /mit/i.test(name));
  const isChoice = /\bOR\b|\//.test(license) && !/\bAND\b/.test(license);
  return isChoice && mit.length > 0 ? mit : all;
}

if (import.meta.url === pathToFileURL(argv[1] ?? '').href) {
  writeFileSync(
    join('dist', 'licenses.txt'),
    toNotices([...rustParts(), ...screenParts()]),
  );
}
