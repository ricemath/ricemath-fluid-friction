Feature: Java binds native uncertainty propagation
  Measured overloads and Propagate methods call the C _propagate functions. Proof: java/src/test/java/com/ricemath/fluidfriction/PropagateTest.java, run by tools/gate.sh.

  Scenario: Complete binding coverage
    Given every in-scope Java method
    When its measured overload and Propagate methods are looked up
    Then all 40 exist and delegate to the C _propagate function

  Scenario: Correlated and exact inputs
    Given measured inputs with omitted or explicit correlation
    When propagation runs
    Then the nominal has the plain result bits and the variance follows the correlation sum

  Scenario: Input interval crosses a limit
    Given a nominal input whose interval leaves its range
    When the overload runs
    Then the result carries a near_limit warning and one WARNING log record

  Scenario: Native errors retain their context
    Given an input out of range or a bad correlation
    When Java invokes the method
    Then the exception has the matching kind and names the input or output

  Scenario: Jump output availability
    Given a jump at Re 2040 with a nonzero standard deviation
    When propagation runs
    Then the single output is unavailable and the binding exception is raised

  Scenario: Propagation passes repository checks
    Given the binding changes
    When tools/gate.sh runs
    Then it exits 0 with GATE GREEN as its last line
