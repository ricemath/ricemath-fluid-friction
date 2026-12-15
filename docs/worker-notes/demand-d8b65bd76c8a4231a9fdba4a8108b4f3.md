I will port the two explicit correlation modules to the existing Ada generic API.
I will add tests first, replay both fixture precisions, and preserve Rust checks and operation order.
I will restrict implementation changes to ada/ and run the declared project gate.
Extended the existing dual-precision replay to all ten new functions before implementation; checking the expected missing-package failure.
