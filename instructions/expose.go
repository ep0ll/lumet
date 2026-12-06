package instructions

import (
	"context"
	"fmt"
	"net"
	"strconv"
	"strings"

	"github.com/pkg/errors"
)

// Expose marks one or more container ports (e.g. "80", "8080/tcp", "8000-8010/udp")
// as exposed in the OCI image configuration (Dockerfile EXPOSE).
func Expose(ports ...string) Instruction {
	return InstructionFunc(func(ctx context.Context, s *State) error {
		if len(ports) == 0 {
			return nil
		}
		var expanded []string
		for _, p := range ports {
			words, err := s.ExpandWords(ctx, p)
			if err != nil {
				return err
			}
			expanded = append(expanded, words...)
		}

		parsed, err := parseExposePorts(expanded)
		if err != nil {
			return err
		}

		if s.Image.Config.ExposedPorts == nil {
			s.Image.Config.ExposedPorts = make(map[string]struct{}, len(parsed))
		}
		for _, p := range parsed {
			s.Image.Config.ExposedPorts[p] = struct{}{}
		}
		s.CommitHistory(fmt.Sprintf("EXPOSE %s", strings.Join(parsed, " ")), false)
		return nil
	})
}

func parseExposePorts(ports []string) ([]string, error) {
	var out []string
	for _, raw := range ports {
		proto, portSpec, err := splitProtoPort(raw)
		if err != nil {
			return nil, err
		}
		_, _, containerPort := splitHostContainerPort(portSpec)
		if containerPort == "" {
			return nil, errors.Errorf("no port specified: %s", raw)
		}
		startPort, endPort, err := parsePortRange(containerPort)
		if err != nil {
			return nil, errors.Wrapf(err, "invalid port specification %q", raw)
		}
		for p := startPort; p <= endPort; p++ {
			out = append(out, fmt.Sprintf("%d/%s", p, proto))
		}
	}
	return out, nil
}

func splitProtoPort(raw string) (string, string, error) {
	parts := strings.Split(raw, "/")
	switch len(parts) {
	case 1:
		return "tcp", raw, nil
	case 2:
		proto := strings.ToLower(parts[1])
		if proto == "" {
			proto = "tcp"
		}
		if proto != "tcp" && proto != "udp" && proto != "sctp" {
			return "", "", errors.Errorf("invalid proto %q in EXPOSE %q", proto, raw)
		}
		return proto, parts[0], nil
	default:
		return "", "", errors.Errorf("invalid port format %q", raw)
	}
}

func splitHostContainerPort(raw string) (hostIP, hostPort, containerPort string) {
	if strings.HasPrefix(raw, "[") {
		if host, port, err := net.SplitHostPort(raw); err == nil {
			return host, "", port
		}
	}
	parts := strings.Split(raw, ":")
	switch len(parts) {
	case 1:
		return "", "", parts[0]
	case 2:
		return "", parts[0], parts[1]
	default:
		return parts[0], parts[1], parts[2]
	}
}

func parsePortRange(ports string) (int, int, error) {
	if !strings.Contains(ports, "-") {
		p, err := strconv.Atoi(ports)
		if err != nil || p < 1 || p > 65535 {
			return 0, 0, errors.Errorf("invalid port %q", ports)
		}
		return p, p, nil
	}
	startStr, endStr, _ := strings.Cut(ports, "-")
	start, err := strconv.Atoi(startStr)
	if err != nil || start < 1 || start > 65535 {
		return 0, 0, errors.Errorf("invalid start port %q", startStr)
	}
	end, err := strconv.Atoi(endStr)
	if err != nil || end < 1 || end > 65535 || end < start {
		return 0, 0, errors.Errorf("invalid port range %q", ports)
	}
	return start, end, nil
}
