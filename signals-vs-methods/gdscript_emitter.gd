extends Node
class_name GDScriptEmitter

signal emitted(param1: float, param2: int)

@export var listener: GDScriptListener
@export_range(0, 10000000) var iterations: int = 10000000

func _ready() -> void:
	print("Language	", iterations, " signal emitions, s	", iterations, " method calls, s	Average emit time, ns	Average call time, ns")
	var start = Time.get_ticks_usec()
	for i in range(0, iterations):
		emitted.emit(99.99, -8)
	var finish = Time.get_ticks_usec()
	var elapsed_time : float = finish - start
	var signal_time = elapsed_time / 1000000
	var signal_avg_time = elapsed_time / iterations
	
	start = Time.get_ticks_usec()
	for i in range(0, iterations):
		listener.method(99.99, -8)
	finish = Time.get_ticks_usec()
	elapsed_time = finish - start
	var method_time = elapsed_time / 1000000
	var method_avg_time = elapsed_time / iterations
	
	print("GDScript	", signal_time, "	", method_time, "	", signal_avg_time, "	", method_avg_time)
