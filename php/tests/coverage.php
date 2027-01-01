<?php

declare(strict_types=1);

// Each function of the C headers needs a call in php/src/ or a line in php/not-in-this-package.tsv.

require __DIR__ . '/check.php';

$names = Check::headerNames();
Check::that($names !== [], 'the C headers hold no function name');

$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$skipped = [];
$tsv = dirname(__DIR__) . '/not-in-this-package.tsv';
foreach (is_file($tsv) ? (file($tsv, FILE_IGNORE_NEW_LINES) ?: []) : [] as $line) {
    if ($line === '' || $line[0] === '#') {
        continue;
    }
    $parts = explode("\t", $line);
    Check::that(count($parts) === 2 && trim($parts[1]) !== '', "not-in-this-package.tsv needs function, tab, reason: $line");
    $skipped[$parts[0]] = true;
    Check::that(in_array($parts[0], $names, true), "not-in-this-package.tsv names an unknown function: $parts[0]");
}
/** @return list<string> the names with no call in the source and no line in the list */
function missing(array $names, string $source, array $skipped): array
{
    return array_values(array_filter(
        $names,
        static fn (string $n): bool => !str_contains($source, '->rm_friction_' . $n . '(') && !isset($skipped[$n])
    ));
}

foreach (missing($names, $source, $skipped) as $name) {
    Check::that(false, "no PHP call and no line in not-in-this-package.tsv for $name");
}

// The test itself: a function with no call and no line is found and named; a line removes it.
$probe = $names[0] ?? 'colebrook';
$without = str_replace('->rm_friction_' . $probe . '(', '->renamed_' . $probe . '(', $source);
Check::that(missing($names, $without, $skipped) === [$probe], "the coverage test does not find $probe");
Check::that(missing($names, $without, $skipped + [$probe => true]) === [], 'a line in the list does not remove the function');
exit(Check::finish('coverage'));
