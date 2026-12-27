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
foreach ($names as $name) {
    $called = str_contains($source, '->rm_friction_' . $name . '(');
    Check::that($called || isset($skipped[$name]), "no PHP call and no line in not-in-this-package.tsv for $name");
}
exit(Check::finish('coverage'));
