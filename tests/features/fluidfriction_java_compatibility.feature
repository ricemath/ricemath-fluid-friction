Feature: Java compatibility and reference replay
  Proof: java/src/test/java/com/ricemath/fluidfriction/ReferenceReplayTest.java, PropagateTest.java and ReadmeTest.java, run by tools/gate.sh, and tests/java_compat.rs.

  Scenario: Plain double and float calls
    Given plain Java calls with double and float arguments
    When they are compiled and run without casts
    Then overload resolution is unambiguous and the result bits are the plain bits

  Scenario: Plain API remains unchanged
    Given the plain Java methods
    When the compatibility checks run
    Then the plain methods keep their signatures and the gate runs the old tests unchanged

  Scenario: Replay uncertainty reference
    Given tests/data/uncertain_reference.tsv
    When its rows are replayed through the overloads and the Propagate methods
    Then value, gradient and plain nominal bits agree with the table

  Scenario: End-to-end errors and warnings
    Given error, limit and corner cases
    When the Java tests run
    Then errors name the reason and input and near-limit cases carry near_limit warnings

  Scenario: Plain-first Java documentation
    Given java/README.md
    When the documentation checks run
    Then the opening example has no uncertainty words and a later section shows both calls and says plain calls do not change

  Scenario: Completed Java binding passes the gate
    Given the completed head
    When tools/gate.sh runs
    Then it exits 0 with GATE GREEN as its last line

  Scenario: Combined scope and runtime limits
    Given the combined changes
    When scope and test duration are checked
    Then the work stays within the limits and the Petri net is unchanged
