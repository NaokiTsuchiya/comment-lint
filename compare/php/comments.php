<?php

$root = $argv[1];
$found = [];
$files = new RecursiveIteratorIterator(
    new RecursiveDirectoryIterator($root, FilesystemIterator::SKIP_DOTS | FilesystemIterator::UNIX_PATHS)
);
foreach ($files as $file) {
    if ($file->getExtension() !== 'php') {
        continue;
    }
    $source = file_get_contents($file->getPathname());
    try {
        $tokens = token_get_all($source, TOKEN_PARSE);
        $ok = true;
    } catch (ParseError) {
        $tokens = [];
        $ok = false;
    }
    $lines = [];
    foreach ($tokens as $token) {
        if (is_array($token) && in_array($token[0], [T_COMMENT, T_DOC_COMMENT], true)) {
            array_push($lines, ...range($token[2], $token[2] + substr_count(rtrim($token[1]), "\n")));
        }
    }
    $found[substr($file->getPathname(), strlen($root) + 1)] = ['ok' => $ok, 'lines' => $lines];
}
echo json_encode($found, JSON_THROW_ON_ERROR);
