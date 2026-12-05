package antrt

import (
	"context"
	"fmt"
	"reflect"
	"sync"

	"ant-lang.org"
	"ant-lang.org/value"
	"github.com/ep0ll/lumet/starlarkrt"
)

// Wrapper is implemented by Go value wrappers exposed to Ant.
type Wrapper interface {
	value.Value
	GoValue() any
}

// ExternalValue wraps an arbitrary Go value as an Ant value.
type ExternalValue struct {
	Val any
}

func (e *ExternalValue) GoValue() any   { return e.Val }
func (e *ExternalValue) String() string { return fmt.Sprintf("<go %T>", e.Val) }

var (
	regMu sync.RWMutex
	reg   = map[reflect.Type]func(any) value.Value{}
)

// RegisterStruct registers an Ant wrapper constructor for struct type T.
func RegisterStruct[T any](fn func(*T) value.Value) {
	t := reflect.TypeFor[T]()
	pt := reflect.TypeFor[*T]()
	regMu.Lock()
	defer regMu.Unlock()
	reg[pt] = func(v any) value.Value {
		p, _ := v.(*T)
		if p == nil {
			return value.Void
		}
		return fn(p)
	}
	reg[t] = func(v any) value.Value {
		val, _ := v.(T)
		p := new(T)
		*p = val
		return fn(p)
	}
}

// RegisterValue registers an Ant wrapper constructor for non-struct type T.
func RegisterValue[T any](fn func(T) value.Value) {
	t := reflect.TypeFor[T]()
	regMu.Lock()
	defer regMu.Unlock()
	reg[t] = func(v any) value.Value {
		if v == nil {
			return value.Void
		}
		val, ok := v.(T)
		if !ok {
			return value.Void
		}
		return fn(val)
	}
}

// FromGo converts a Go value into an Ant value.Value.
func FromGo(v any) value.Value {
	if v == nil {
		return value.Void
	}
	if av, ok := v.(value.Value); ok {
		return av
	}
	rv := reflect.ValueOf(v)
	switch rv.Kind() {
	case reflect.Ptr, reflect.Interface, reflect.Slice, reflect.Map, reflect.Func, reflect.Chan:
		if rv.IsNil() {
			return value.Void
		}
	}

	regMu.RLock()
	fn, ok := reg[rv.Type()]
	regMu.RUnlock()
	if ok {
		return fn(v)
	}

	switch rv.Kind() {
	case reflect.Bool:
		return rv.Bool()
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		if rv.Type().PkgPath() == "" {
			return rv.Int()
		}
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		if rv.Type().PkgPath() == "" {
			return int64(rv.Uint())
		}
	case reflect.Float32, reflect.Float64:
		if rv.Type().PkgPath() == "" {
			return rv.Float()
		}
	case reflect.String:
		if rv.Type().PkgPath() == "" {
			return rv.String()
		}
	case reflect.Slice:
		if rv.Type().Elem().Kind() == reflect.Uint8 && rv.Type().PkgPath() == "" {
			return value.CopyBytes(rv.Bytes())
		}
		elems := make([]value.Value, rv.Len())
		for i := range rv.Len() {
			elems[i] = FromGo(rv.Index(i).Interface())
		}
		return value.NewArray(elems)
	}
	return &ExternalValue{Val: v}
}

// UnpackAs converts an Ant value.Value into Go type T.
func UnpackAs[T any](rt ant.Runtime, v value.Value) (T, error) {
	var zero T
	target := reflect.TypeFor[T]()
	if target == reflect.TypeFor[context.Context]() {
		if rt != nil {
			return any(rt.Context()).(T), nil
		}
		return any(context.Background()).(T), nil
	}
	if v == nil || v == value.Void {
		switch target.Kind() {
		case reflect.Ptr, reflect.Interface, reflect.Slice, reflect.Map, reflect.Func:
			return zero, nil
		default:
			return zero, fmt.Errorf("got void, want %s", target)
		}
	}
	if w, ok := v.(Wrapper); ok {
		gv := w.GoValue()
		if gv != nil {
			rv := reflect.ValueOf(gv)
			if target.Kind() == reflect.Interface && rv.Kind() == reflect.Ptr && !rv.IsNil() && rv.Elem().Type().AssignableTo(target) {
				return rv.Elem().Interface().(T), nil
			}
			if rv.Type() == target {
				return gv.(T), nil
			}
			if rv.Type().AssignableTo(target) {
				if target.Kind() != reflect.Interface {
					return rv.Convert(target).Interface().(T), nil
				}
				return gv.(T), nil
			}
			if rv.Kind() == reflect.Ptr && !rv.IsNil() && rv.Elem().Type().AssignableTo(target) {
				return rv.Elem().Interface().(T), nil
			}
		}
	}

	switch target.Kind() {
	case reflect.Bool:
		b, ok := v.(bool)
		if !ok {
			return zero, fmt.Errorf("want bool, got %T", v)
		}
		out := reflect.New(target).Elem()
		out.SetBool(b)
		return out.Interface().(T), nil
	case reflect.String:
		s, ok := v.(string)
		if !ok {
			return zero, fmt.Errorf("want string, got %T", v)
		}
		out := reflect.New(target).Elem()
		out.SetString(s)
		return out.Interface().(T), nil
	case reflect.Int, reflect.Int8, reflect.Int16, reflect.Int32, reflect.Int64:
		i, ok := v.(int64)
		if !ok {
			return zero, fmt.Errorf("want int64, got %T", v)
		}
		out := reflect.New(target).Elem()
		out.SetInt(i)
		return out.Interface().(T), nil
	case reflect.Uint, reflect.Uint8, reflect.Uint16, reflect.Uint32, reflect.Uint64, reflect.Uintptr:
		i, ok := v.(int64)
		if !ok {
			return zero, fmt.Errorf("want int64, got %T", v)
		}
		out := reflect.New(target).Elem()
		out.SetUint(uint64(i))
		return out.Interface().(T), nil
	case reflect.Float32, reflect.Float64:
		f, ok := v.(float64)
		if !ok {
			return zero, fmt.Errorf("want float64, got %T", v)
		}
		out := reflect.New(target).Elem()
		out.SetFloat(f)
		return out.Interface().(T), nil
	case reflect.Slice:
		if target.Elem().Kind() == reflect.Uint8 {
			if b, ok := v.(*value.Bytes); ok {
				return any(b.Snapshot()).(T), nil
			}
			if s, ok := v.(string); ok {
				return any([]byte(s)).(T), nil
			}
		}
		arr, ok := v.(*value.Array)
		if !ok {
			return zero, fmt.Errorf("want array, got %T", v)
		}
		out := reflect.MakeSlice(target, arr.Len(), arr.Len())
		for i := range arr.Len() {
			elem, _ := arr.Get(i)
			ev, err := unpackReflect(rt, elem, target.Elem())
			if err != nil {
				return zero, err
			}
			out.Index(i).Set(ev)
		}
		return out.Interface().(T), nil
	}
	return zero, fmt.Errorf("cannot unpack %T into %s", v, target)
}

func unpackReflect(rt ant.Runtime, v value.Value, target reflect.Type) (reflect.Value, error) {
	if w, ok := v.(Wrapper); ok && w.GoValue() != nil {
		rv := reflect.ValueOf(w.GoValue())
		if rv.Type().AssignableTo(target) {
			return rv, nil
		}
	}
	switch target.Kind() {
	case reflect.String:
		if s, ok := v.(string); ok {
			out := reflect.New(target).Elem()
			out.SetString(s)
			return out, nil
		}
	case reflect.Int, reflect.Int64:
		if i, ok := v.(int64); ok {
			out := reflect.New(target).Elem()
			out.SetInt(i)
			return out, nil
		}
	}
	return reflect.Value{}, fmt.Errorf("cannot unpack %T into %s", v, target)
}

// AntName converts a Go identifier to snake_case for Ant.
func AntName(goName string) string {
	return starlarkrt.StarlarkName(goName)
}
