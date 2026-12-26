extends Reference
# Asks the fight library thousands of fixed questions and boils the answers down to two numbers.
# A phone must get exactly the same two numbers as a PC, or online matches would drift apart.

const MATHS = 3106081805856
const MOVES = 119060589226291

var state = 12345

func next(count):
	state = (state * 1103515245 + 12345) & 0x7fffffff
	return (state >> 8) % count

func number(size):
	return "%s%d.%05d" % ["-" if next(2) else "", next(size), next(100000)]

func mix(total, answer):
	return (total * 31 + var2str(answer).hash()) & 0x7fffffffffff

func maths(tool_, rounds):
	var calls = {"add": 2, "sub": 2, "mul": 2, "div": 2, "gt": 2, "round": 1, "floor": 1, "vec_len": 2, "vec_dist": 4, "normalized_vec": 2, "normalized_vec_times": 3, "rotate_vec": 3, "angle_to_vec": 1, "vec_to_angle": 2, "lerp_string": 3, "lerp_angle": 3, "angle_dist": 2, "deg2rad": 1, "get_x_intercept": 4}
	state = 12345
	var total = 0
	for _i in rounds:
		for call_ in calls:
			var values = []
			for _j in calls[call_]:
				values.append(number(7 if next(2) else 400))
			total = mix(total, tool_.callv(call_, values))
	return total

func moves(Body, rounds):
	state = 54321
	var total = 0
	for _i in rounds:
		var body = Body.new()
		body.set_gravity("0.%d" % (next(9) + 1))
		body.set_ground_friction("0.%d" % (next(9) + 1))
		body.set_air_friction("0.%d" % (next(9) + 1))
		body.set_max_ground_speed("%d" % (next(12) + 1))
		body.set_max_air_speed("%d" % (next(12) + 1))
		body.set_max_fall_speed("%d" % (next(12) + 1))
		for _j in 30:
			match next(5):
				0: body.apply_force_relative_str(number(12), number(12))
				1: body.set_facing(1 if next(2) else -1)
				2: body.add_pushback(number(6))
				3: body.move_directly_str(number(4), number(4))
			body.apply_grav()
			body.apply_fric()
			body.apply_pushback(1)
			body.apply_forces()
			total = mix(total, body.get_data())
	return total
