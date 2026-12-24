<?php

// A header that is detached from the code below.

declare(strict_types=1);

namespace App;

use App\Contracts\Clock; // imported for the constructor

/**
 * Formats prices.
 *
 * @param int $cents
 */
final class Price
{
    /** @var array<string, int> */
    private array $rates = [];

    /**
     * @param array{
     *     currency: string,
     *     cents: int,
     * } $row
     * @return list<string>
     *
     * @phpstan-assert !null $row
     */
    public function format(array $row): array
    {
        // The amount must never be rounded here,
        // because the ledger stores cents.
        $cents = $row['cents'];
        $limit = 500; // cents
        $label = "#{$cents} // not a comment";
        # A hash comment that says nothing useful.
        /* a block comment */
        $text = <<<TXT
        // inside a heredoc
        # also inside
        TXT;
        // one
        // two
        // three
        /** @phpstan-ignore-next-line */
        return [$label, $text, (string) $limit];
    }

    // @phpstan-ignore method.unused
    private function unused(): void {} // TODO remove

    /**
     * {@inheritDoc}
     * @author Someone
     */
    public function name(): string
    {
        return 'price'; // previously "cost"
    }
}
