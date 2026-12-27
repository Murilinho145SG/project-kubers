package kubers.krs;

import com.dylibso.chicory.compiler.MachineFactoryCompiler;
import com.dylibso.chicory.runtime.Instance;
import com.dylibso.chicory.runtime.Machine;
import com.dylibso.chicory.wasm.Parser;
import com.dylibso.chicory.wasm.WasmModule;
import java.util.function.Function;

/** A program, ready to be started any number of times. */
record Code(WasmModule module, Function<Instance, Machine> machine) {
    static Code compile(byte[] bytes) throws Failure {
        try {
            WasmModule module = Parser.parse(bytes);
            return new Code(module, MachineFactoryCompiler.compile(module));
        } catch (RuntimeException error) {
            throw new Failure(Failure.Kind.CANNOT_START, String.valueOf(error.getMessage()), error);
        }
    }
}
