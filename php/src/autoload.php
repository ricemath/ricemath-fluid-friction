<?php

declare(strict_types=1);

// Loader for a program that does not use Composer: require this file once.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\FluidFriction\\';
    if (strncmp($class, $prefix, strlen($prefix)) !== 0) {
        return;
    }
    $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
    if (is_file($file)) {
        require $file;
    }
});
