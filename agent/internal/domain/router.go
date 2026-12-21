// Package domain is layer 1: pure business model, no I/O and no framework imports.
package domain

import "errors"

var (
	ErrInvalidRouter      = errors.New("router id and address are required")
	ErrInvalidHotspotUser = errors.New("hotspot username and password are required")
	ErrInvalidQueue       = errors.New("queue target and max-limit are required")
)

type Router struct {
	ID      string
	Address string
}

func NewRouter(id, address string) (Router, error) {
	if id == "" || address == "" {
		return Router{}, ErrInvalidRouter
	}
	return Router{ID: id, Address: address}, nil
}

type HotspotUser struct {
	Username string
	Password string
	Profile  string
}

func NewHotspotUser(username, password, profile string) (HotspotUser, error) {
	if username == "" || password == "" {
		return HotspotUser{}, ErrInvalidHotspotUser
	}
	if profile == "" {
		profile = "default"
	}
	return HotspotUser{Username: username, Password: password, Profile: profile}, nil
}

type QueueSpec struct {
	Target   string
	MaxLimit string
}

func NewQueueSpec(target, maxLimit string) (QueueSpec, error) {
	if target == "" || maxLimit == "" {
		return QueueSpec{}, ErrInvalidQueue
	}
	return QueueSpec{Target: target, MaxLimit: maxLimit}, nil
}
