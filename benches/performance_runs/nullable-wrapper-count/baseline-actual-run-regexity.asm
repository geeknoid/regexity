
target/structural-count-focused/.focused-artifacts/63c80223452a3582d0e7731e2f2b50cf0e42a0fe03205ac4a49564090927c735-33gmarne/focused-f6d8b9bb0affc82d:     file format elf64-x86-64


Disassembly of section .text:

00000000000f9d00 <<regexity_focused_instructions::Input>::run_regexity>:
   f9d00:	55                   	push   %rbp
   f9d01:	41 57                	push   %r15
   f9d03:	41 56                	push   %r14
   f9d05:	41 55                	push   %r13
   f9d07:	41 54                	push   %r12
   f9d09:	53                   	push   %rbx
   f9d0a:	48 81 ec e8 01 00 00 	sub    $0x1e8,%rsp
   f9d11:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   f9d18:	00 00 
   f9d1a:	48 89 84 24 e0 01 00 	mov    %rax,0x1e0(%rsp)
   f9d21:	00 
   f9d22:	48 8b 47 38          	mov    0x38(%rdi),%rax
   f9d26:	48 89 84 24 00 01 00 	mov    %rax,0x100(%rsp)
   f9d2d:	00 
   f9d2e:	48 8d 84 24 00 01 00 	lea    0x100(%rsp),%rax
   f9d35:	00 
   f9d36:	4c 8b a4 24 00 01 00 	mov    0x100(%rsp),%r12
   f9d3d:	00 
   f9d3e:	4d 85 e4             	test   %r12,%r12
   f9d41:	0f 84 00 02 00 00    	je     f9f47 <<regexity_focused_instructions::Input>::run_regexity+0x247>
   f9d47:	48 8b 47 08          	mov    0x8(%rdi),%rax
   f9d4b:	48 89 44 24 08       	mov    %rax,0x8(%rsp)
   f9d50:	48 8b 6f 10          	mov    0x10(%rdi),%rbp
   f9d54:	0f b6 47 40          	movzbl 0x40(%rdi),%eax
   f9d58:	3c 03                	cmp    $0x3,%al
   f9d5a:	0f 87 d4 02 00 00    	ja     fa034 <<regexity_focused_instructions::Input>::run_regexity+0x334>
   f9d60:	0f b6 c0             	movzbl %al,%eax
   f9d63:	48 8d 0d 36 ff f4 ff 	lea    -0xb00ca(%rip),%rcx        # 49ca0 <GCC_except_table142+0x975c>
   f9d6a:	48 63 04 81          	movslq (%rcx,%rax,4),%rax
   f9d6e:	48 01 c8             	add    %rcx,%rax
   f9d71:	ff e0                	jmp    *%rax
   f9d73:	48 8d 9c 24 00 01 00 	lea    0x100(%rsp),%rbx
   f9d7a:	00 
   f9d7b:	4c 8b 35 9e 63 17 00 	mov    0x17639e(%rip),%r14        # 270120 <_DYNAMIC+0x4e0>
   f9d82:	eb 2a                	jmp    f9dae <<regexity_focused_instructions::Input>::run_regexity+0xae>
   f9d84:	66 66 66 2e 0f 1f 84 	data16 data16 cs nopw 0x0(%rax,%rax,1)
   f9d8b:	00 00 00 00 00 
   f9d90:	e8 1b da ff ff       	call   f77b0 <regexity::helpers::search::run_forward::<7, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::next_start, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::altsw_53>>
   f9d95:	83 bc 24 10 01 00 00 	cmpl   $0x2,0x110(%rsp)
   f9d9c:	02 
   f9d9d:	0f 95 84 24 00 01 00 	setne  0x100(%rsp)
   f9da4:	00 
   f9da5:	49 ff cc             	dec    %r12
   f9da8:	0f 84 99 01 00 00    	je     f9f47 <<regexity_focused_instructions::Input>::run_regexity+0x247>
   f9dae:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   f9db3:	48 89 84 24 00 01 00 	mov    %rax,0x100(%rsp)
   f9dba:	00 
   f9dbb:	48 89 ac 24 08 01 00 	mov    %rbp,0x108(%rsp)
   f9dc2:	00 
   f9dc3:	48 8b b4 24 00 01 00 	mov    0x100(%rsp),%rsi
   f9dca:	00 
   f9dcb:	48 8b 94 24 08 01 00 	mov    0x108(%rsp),%rdx
   f9dd2:	00 
   f9dd3:	48 89 df             	mov    %rbx,%rdi
   f9dd6:	31 c9                	xor    %ecx,%ecx
   f9dd8:	48 81 fa 01 10 00 00 	cmp    $0x1001,%rdx
   f9ddf:	72 af                	jb     f9d90 <<regexity_focused_instructions::Input>::run_regexity+0x90>
   f9de1:	41 ff d6             	call   *%r14
   f9de4:	eb af                	jmp    f9d95 <<regexity_focused_instructions::Input>::run_regexity+0x95>
   f9de6:	48 8d 9c 24 00 01 00 	lea    0x100(%rsp),%rbx
   f9ded:	00 
   f9dee:	4c 8b 35 33 63 17 00 	mov    0x176333(%rip),%r14        # 270128 <_DYNAMIC+0x4e8>
   f9df5:	4c 8d 7c 24 20       	lea    0x20(%rsp),%r15
   f9dfa:	4c 8b 2d 7f 60 17 00 	mov    0x17607f(%rip),%r13        # 26fe80 <_DYNAMIC+0x240>
   f9e01:	eb 16                	jmp    f9e19 <<regexity_focused_instructions::Input>::run_regexity+0x119>
   f9e03:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   f9e0a:	84 00 00 00 00 00 
   f9e10:	49 ff cc             	dec    %r12
   f9e13:	0f 84 2e 01 00 00    	je     f9f47 <<regexity_focused_instructions::Input>::run_regexity+0x247>
   f9e19:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   f9e1e:	48 89 84 24 00 01 00 	mov    %rax,0x100(%rsp)
   f9e25:	00 
   f9e26:	48 89 ac 24 08 01 00 	mov    %rbp,0x108(%rsp)
   f9e2d:	00 
   f9e2e:	48 8b 94 24 00 01 00 	mov    0x100(%rsp),%rdx
   f9e35:	00 
   f9e36:	48 8b 8c 24 08 01 00 	mov    0x108(%rsp),%rcx
   f9e3d:	00 
   f9e3e:	48 89 df             	mov    %rbx,%rdi
   f9e41:	45 31 c0             	xor    %r8d,%r8d
   f9e44:	c5 f8 77             	vzeroupper
   f9e47:	41 ff d6             	call   *%r14
   f9e4a:	c5 fc 10 84 24 c0 01 	vmovups 0x1c0(%rsp),%ymm0
   f9e51:	00 00 
   f9e53:	c5 fc 11 84 24 e0 00 	vmovups %ymm0,0xe0(%rsp)
   f9e5a:	00 00 
   f9e5c:	c5 fc 10 84 24 a0 01 	vmovups 0x1a0(%rsp),%ymm0
   f9e63:	00 00 
   f9e65:	c5 fc 11 84 24 c0 00 	vmovups %ymm0,0xc0(%rsp)
   f9e6c:	00 00 
   f9e6e:	c5 fc 10 84 24 80 01 	vmovups 0x180(%rsp),%ymm0
   f9e75:	00 00 
   f9e77:	c5 fc 11 84 24 a0 00 	vmovups %ymm0,0xa0(%rsp)
   f9e7e:	00 00 
   f9e80:	c5 fc 10 84 24 00 01 	vmovups 0x100(%rsp),%ymm0
   f9e87:	00 00 
   f9e89:	c5 fc 10 8c 24 20 01 	vmovups 0x120(%rsp),%ymm1
   f9e90:	00 00 
   f9e92:	c5 fc 10 94 24 40 01 	vmovups 0x140(%rsp),%ymm2
   f9e99:	00 00 
   f9e9b:	c5 fc 10 9c 24 60 01 	vmovups 0x160(%rsp),%ymm3
   f9ea2:	00 00 
   f9ea4:	c5 fc 11 9c 24 80 00 	vmovups %ymm3,0x80(%rsp)
   f9eab:	00 00 
   f9ead:	c5 fc 11 54 24 60    	vmovups %ymm2,0x60(%rsp)
   f9eb3:	c5 fc 11 4c 24 40    	vmovups %ymm1,0x40(%rsp)
   f9eb9:	c5 fc 11 44 24 20    	vmovups %ymm0,0x20(%rsp)
   f9ebf:	48 8b 44 24 20       	mov    0x20(%rsp),%rax
   f9ec4:	48 83 f8 ff          	cmp    $0xffffffffffffffff,%rax
   f9ec8:	0f 84 42 ff ff ff    	je     f9e10 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   f9ece:	48 83 f8 02          	cmp    $0x2,%rax
   f9ed2:	0f 85 38 ff ff ff    	jne    f9e10 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   f9ed8:	48 8b 44 24 28       	mov    0x28(%rsp),%rax
   f9edd:	48 85 c0             	test   %rax,%rax
   f9ee0:	0f 84 2a ff ff ff    	je     f9e10 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   f9ee6:	48 8b 7c 24 30       	mov    0x30(%rsp),%rdi
   f9eeb:	48 c1 e0 03          	shl    $0x3,%rax
   f9eef:	48 8d 34 40          	lea    (%rax,%rax,2),%rsi
   f9ef3:	ba 08 00 00 00       	mov    $0x8,%edx
   f9ef8:	c5 f8 77             	vzeroupper
   f9efb:	41 ff d5             	call   *%r13
   f9efe:	e9 0d ff ff ff       	jmp    f9e10 <<regexity_focused_instructions::Input>::run_regexity+0x110>
   f9f03:	48 8d 9c 24 00 01 00 	lea    0x100(%rsp),%rbx
   f9f0a:	00 
   f9f0b:	0f 1f 44 00 00       	nopl   0x0(%rax,%rax,1)
   f9f10:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   f9f15:	48 89 84 24 00 01 00 	mov    %rax,0x100(%rsp)
   f9f1c:	00 
   f9f1d:	48 89 ac 24 08 01 00 	mov    %rbp,0x108(%rsp)
   f9f24:	00 
   f9f25:	48 8b bc 24 00 01 00 	mov    0x100(%rsp),%rdi
   f9f2c:	00 
   f9f2d:	48 8b b4 24 08 01 00 	mov    0x108(%rsp),%rsi
   f9f34:	00 
   f9f35:	e8 b6 f4 ff ff       	call   f93f0 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>>
   f9f3a:	48 89 84 24 00 01 00 	mov    %rax,0x100(%rsp)
   f9f41:	00 
   f9f42:	49 ff cc             	dec    %r12
   f9f45:	75 c9                	jne    f9f10 <<regexity_focused_instructions::Input>::run_regexity+0x210>
   f9f47:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   f9f4e:	00 00 
   f9f50:	48 3b 84 24 e0 01 00 	cmp    0x1e0(%rsp),%rax
   f9f57:	00 
   f9f58:	0f 85 ce 00 00 00    	jne    fa02c <<regexity_focused_instructions::Input>::run_regexity+0x32c>
   f9f5e:	48 81 c4 e8 01 00 00 	add    $0x1e8,%rsp
   f9f65:	5b                   	pop    %rbx
   f9f66:	41 5c                	pop    %r12
   f9f68:	41 5d                	pop    %r13
   f9f6a:	41 5e                	pop    %r14
   f9f6c:	41 5f                	pop    %r15
   f9f6e:	5d                   	pop    %rbp
   f9f6f:	c5 f8 77             	vzeroupper
   f9f72:	c3                   	ret
   f9f73:	48 8d 9c 24 00 01 00 	lea    0x100(%rsp),%rbx
   f9f7a:	00 
   f9f7b:	eb 27                	jmp    f9fa4 <<regexity_focused_instructions::Input>::run_regexity+0x2a4>
   f9f7d:	0f 1f 00             	nopl   (%rax)
   f9f80:	4c 89 b4 24 00 01 00 	mov    %r14,0x100(%rsp)
   f9f87:	00 
   f9f88:	4c 89 ac 24 08 01 00 	mov    %r13,0x108(%rsp)
   f9f8f:	00 
   f9f90:	c5 f8 28 44 24 10    	vmovaps 0x10(%rsp),%xmm0
   f9f96:	c5 f8 11 84 24 10 01 	vmovups %xmm0,0x110(%rsp)
   f9f9d:	00 00 
   f9f9f:	49 ff cc             	dec    %r12
   f9fa2:	74 a3                	je     f9f47 <<regexity_focused_instructions::Input>::run_regexity+0x247>
   f9fa4:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   f9fa9:	48 89 84 24 00 01 00 	mov    %rax,0x100(%rsp)
   f9fb0:	00 
   f9fb1:	48 89 ac 24 08 01 00 	mov    %rbp,0x108(%rsp)
   f9fb8:	00 
   f9fb9:	4c 8b b4 24 00 01 00 	mov    0x100(%rsp),%r14
   f9fc0:	00 
   f9fc1:	4c 8b bc 24 08 01 00 	mov    0x108(%rsp),%r15
   f9fc8:	00 
   f9fc9:	48 89 df             	mov    %rbx,%rdi
   f9fcc:	4c 89 f6             	mov    %r14,%rsi
   f9fcf:	4c 89 fa             	mov    %r15,%rdx
   f9fd2:	31 c9                	xor    %ecx,%ecx
   f9fd4:	49 81 ff 01 10 00 00 	cmp    $0x1001,%r15
   f9fdb:	73 13                	jae    f9ff0 <<regexity_focused_instructions::Input>::run_regexity+0x2f0>
   f9fdd:	e8 ce d7 ff ff       	call   f77b0 <regexity::helpers::search::run_forward::<7, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::next_start, regexity_focused_instructions::__regexity_focused::__regexity_focusedshort::altsw_53>>
   f9fe2:	eb 12                	jmp    f9ff6 <<regexity_focused_instructions::Input>::run_regexity+0x2f6>
   f9fe4:	66 66 66 2e 0f 1f 84 	data16 data16 cs nopw 0x0(%rax,%rax,1)
   f9feb:	00 00 00 00 00 
   f9ff0:	ff 15 2a 61 17 00    	call   *0x17612a(%rip)        # 270120 <_DYNAMIC+0x4e0>
   f9ff6:	48 8b 84 24 10 01 00 	mov    0x110(%rsp),%rax
   f9ffd:	00 
   f9ffe:	48 83 f8 02          	cmp    $0x2,%rax
   fa002:	4d 0f 45 ef          	cmovne %r15,%r13
   fa006:	b9 00 00 00 00       	mov    $0x0,%ecx
   fa00b:	4c 0f 44 f1          	cmove  %rcx,%r14
   fa00f:	83 f8 02             	cmp    $0x2,%eax
   fa012:	0f 84 68 ff ff ff    	je     f9f80 <<regexity_focused_instructions::Input>::run_regexity+0x280>
   fa018:	c5 f8 28 84 24 00 01 	vmovaps 0x100(%rsp),%xmm0
   fa01f:	00 00 
   fa021:	c5 f8 29 44 24 10    	vmovaps %xmm0,0x10(%rsp)
   fa027:	e9 54 ff ff ff       	jmp    f9f80 <<regexity_focused_instructions::Input>::run_regexity+0x280>
   fa02c:	c5 f8 77             	vzeroupper
   fa02f:	e8 8c d0 14 00       	call   2470c0 <__stack_chk_fail@plt>
   fa034:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   fa039:	48 89 84 24 00 01 00 	mov    %rax,0x100(%rsp)
   fa040:	00 
   fa041:	48 89 ac 24 08 01 00 	mov    %rbp,0x108(%rsp)
   fa048:	00 
   fa049:	48 8d 84 24 00 01 00 	lea    0x100(%rsp),%rax
   fa050:	00 
   fa051:	0f 0b                	ud2

Disassembly of section .init:

Disassembly of section .fini:

Disassembly of section .plt:
