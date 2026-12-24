Feature: Python accepts uncertain inputs
  The ctypes layer evaluates objects with nominal and std_dev through the C _propagate functions.

  Scenario: Plain Python calls remain unchanged
    Given plain numbers
    When a friction function is called
    Then the result is a float with the dispatcher bits and pyrmathuncertain is not imported

  Scenario: Python propagates measured inputs
    Given offline measured objects mixed with plain numbers
    When the function runs
    Then the nominal has the plain result bits and the standard deviation matches the reference table

  Scenario: Python preserves correlations across calls
    Given a measured input used in two calls
    When the results are subtracted
    Then the standard deviation follows the combined derivative

  Scenario: Python rejects invalid inputs
    Given bad standard deviations, bad nominals and uncertain batch elements
    When each case is evaluated
    Then the binding error names the input or a TypeError is raised

  Scenario: Python reports limits and corners
    Given an input whose two-standard-deviation interval leaves its range
    When C propagation runs
    Then NearLimitWarning names the input

  Scenario: Python reports jumps by output
    Given a seam within two standard deviations
    When the result is evaluated
    Then the binding error is raised with a printable reason

  Scenario: Python exposes both call forms
    Given the type stub
    When its overloads are inspected
    Then the plain signature comes first

  Scenario: Python change respects execution guardrails
    Given the new scenarios
    When they run offline
    Then they finish in under one minute
