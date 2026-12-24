Feature: R accepts uncertain inputs
  The R wrappers evaluate S3 objects of class errors through the C _propagate functions.

  Scenario: Plain R calls remain unchanged
    Given plain numbers
    When a friction function is called
    Then the result is a double with the dispatcher bits and the package has no Imports entry

  Scenario: R propagates measured inputs
    Given offline measured objects mixed with plain numbers
    When the function runs
    Then the nominal has the plain result bits and the standard deviation matches the reference table

  Scenario: R preserves correlations across calls
    Given a measured input used in two calls
    When the results are subtracted
    Then the standard deviation follows the combined derivative

  Scenario: R rejects invalid inputs
    Given bad standard deviations, bad nominals and uncertain batch elements
    When each case is evaluated
    Then the binding error names the input or a type error is raised

  Scenario: R reports limits and corners
    Given an input whose two-standard-deviation interval leaves its range
    When C propagation runs
    Then a near_limit warning condition names the input

  Scenario: R reports jumps by output
    Given a seam within two standard deviations
    When the result is evaluated
    Then the binding error is raised with a printable reason

  Scenario: R change respects execution guardrails
    Given the new scenarios
    When they run offline
    Then they finish in under one minute
