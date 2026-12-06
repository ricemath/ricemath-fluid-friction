Feature: Project progress block in README
  Scenario: README refresh uses ordinary project tasks
    Given README.md contains one pair of factory-progress markers
    When the progress block is replaced
    Then only the block between the markers changes
    And no direct development-branch push occurs
    And the tests run under one minute
