<?php

declare(strict_types=1);

// The page php/README.md: its example runs and gives the output that the page shows; the table
// has a line for each function of the C headers; the page has no preparation line.

require __DIR__ . '/check.php';

$root = dirname(__DIR__, 2);
$page = (string) file_get_contents($root . '/php/README.md');

Check::that(!str_contains($page, '<!-- package: in preparation -->'), 'the preparation line is still there');
Check::that(!str_contains($page, 'composer require ricemath/'), 'the page must not show a composer require command');
foreach (['Maven Central', 'Packagist', 'NuGet'] as $word) {
    Check::that(!str_contains($page, $word), "the page names $word");
}
Check::that(str_contains($page, '## Release notes'), 'no release notes');

// The example and its output.
$ok = preg_match('/```php\n(.*?)```\s*\nOutput:\s*\n\s*```text\n(.*?)```/s', $page, $m) === 1;
Check::that($ok, 'no php block with an Output: block after it');
if ($ok) {
    $code = str_replace(
        "require __DIR__ . '/vendor/autoload.php';",
        'require ' . var_export($root . '/php/src/autoload.php', true) . ';',
        $m[1]
    );
    Check::that($code !== $m[1], 'the example does not load vendor/autoload.php');
    $dir = $root . '/target/php';
    is_dir($dir) || mkdir($dir, 0777, true);
    $file = $dir . '/page_example.php';
    file_put_contents($file, $code);
    exec(escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1', $lines, $status);
    $got = implode("\n", $lines) . "\n";
    Check::that($status === 0, 'the example exits with ' . $status);
    Check::that($got === $m[2], "the output differs from the page.\n--- got\n$got--- page\n$m[2]");
}

// The table: each function of the headers is on a line, with all its forms on the same line.
$lines = explode("\n", $page);
$table = array_filter($lines, static fn (string $l): bool => str_starts_with($l, '| `'));
Check::that(count($table) > 0, 'no function table');
foreach (Check::headerNames() as $name) {
    // Number forms are assigned to the separate PHP forms task.
    if (preg_match('/_(ratio|i64)$/', $name) && in_array(preg_replace('/_(ratio|i64)$/', '', $name), Check::headerNames(), true)) {
        continue;
    }
    $php = Check::camel($name);
    $hit = array_filter($table, static fn (string $l): bool => str_contains($l, '`' . $php . '`'));
    Check::that(count($hit) === 1, "the table needs one line with $php (C function $name)");
}
foreach ($table as $line) {
    Check::that(substr_count($line, '|') === 5, "table line has not 4 columns: $line");
}
exit(Check::finish('page'));
