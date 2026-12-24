Feature: Documentation of both call forms
  The Python and R pages show the plain call first and the measured call later.

  Scenario: Documentation introduces plain calls first
    Given the documentation of each existing language directory
    When the page is inspected
    Then a plain example comes first and a later separate section shows both call forms

  Scenario: Documented calls reproduce binding behavior
    Given the documented measured inputs section
    When it is compared with the binding tests
    Then the documented errors and warnings exist in the bindings

  Scenario: All applicable functions are covered
    Given docs/uncertainty-scope.md and the existing language directories
    When the coverage is checked
    Then every function of the R page has a section and no absent language is required

  Scenario: Generated files and pages meet repository rules
    Given the combined changes
    When tools/check_pages.py runs
    Then page checks pass

  Scenario: Combined changes respect execution guardrails
    Given the new scenarios
    When they run offline
    Then they finish in under one minute

  Scenario: Final offline gate passes
    Given the completed head
    When tools/gate.sh runs
    Then the gate script exists and ends with GATE GREEN
