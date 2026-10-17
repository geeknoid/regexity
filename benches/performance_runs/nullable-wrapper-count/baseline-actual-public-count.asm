
target/structural-count-focused/.focused-artifacts/63c80223452a3582d0e7731e2f2b50cf0e42a0fe03205ac4a49564090927c735-33gmarne/focused-f6d8b9bb0affc82d:     file format elf64-x86-64


Disassembly of section .text:

00000000000f93f0 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>>:
   f93f0:	55                   	push   %rbp
   f93f1:	41 57                	push   %r15
   f93f3:	41 56                	push   %r14
   f93f5:	41 55                	push   %r13
   f93f7:	41 54                	push   %r12
   f93f9:	53                   	push   %rbx
   f93fa:	48 83 ec 78          	sub    $0x78,%rsp
   f93fe:	48 89 f3             	mov    %rsi,%rbx
   f9401:	49 89 fe             	mov    %rdi,%r14
   f9404:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   f940b:	00 00 
   f940d:	48 89 44 24 70       	mov    %rax,0x70(%rsp)
   f9412:	48 8d 14 37          	lea    (%rdi,%rsi,1),%rdx
   f9416:	48 8b 05 eb 6c 17 00 	mov    0x176ceb(%rip),%rax        # 270108 <_DYNAMIC+0x4c8>
   f941d:	48 8b 00             	mov    (%rax),%rax
   f9420:	bf 0a 00 00 00       	mov    $0xa,%edi
   f9425:	4c 89 f6             	mov    %r14,%rsi
   f9428:	ff d0                	call   *%rax
   f942a:	a8 01                	test   $0x1,%al
   f942c:	0f 84 0c 03 00 00    	je     f973e <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x34e>
   f9432:	31 ed                	xor    %ebp,%ebp
   f9434:	4c 8d 6c 24 18       	lea    0x18(%rsp),%r13
   f9439:	45 31 c0             	xor    %r8d,%r8d
   f943c:	45 31 ff             	xor    %r15d,%r15d
   f943f:	eb 21                	jmp    f9462 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x72>
   f9441:	66 66 66 66 66 66 2e 	data16 data16 data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   f9448:	0f 1f 84 00 00 00 00 
   f944f:	00 
   f9450:	49 ff c7             	inc    %r15
   f9453:	40 b5 01             	mov    $0x1,%bpl
   f9456:	4d 89 c4             	mov    %r8,%r12
   f9459:	49 39 d8             	cmp    %rbx,%r8
   f945c:	0f 87 50 04 00 00    	ja     f98b2 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4c2>
   f9462:	48 8b 05 b7 6b 17 00 	mov    0x176bb7(%rip),%rax        # 270020 <_DYNAMIC+0x3e0>
   f9469:	48 89 44 24 18       	mov    %rax,0x18(%rsp)
   f946e:	48 c7 44 24 20 3b 10 	movq   $0x103b,0x20(%rsp)
   f9475:	00 00 
   f9477:	48 8b 05 aa 6b 17 00 	mov    0x176baa(%rip),%rax        # 270028 <_DYNAMIC+0x3e8>
   f947e:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   f9483:	48 c7 44 24 30 3b 10 	movq   $0x103b,0x30(%rsp)
   f948a:	00 00 
   f948c:	48 8b 05 9d 6b 17 00 	mov    0x176b9d(%rip),%rax        # 270030 <_DYNAMIC+0x3f0>
   f9493:	48 89 44 24 38       	mov    %rax,0x38(%rsp)
   f9498:	48 c7 44 24 40 3b 10 	movq   $0x103b,0x40(%rsp)
   f949f:	00 00 
   f94a1:	48 8b 05 90 6b 17 00 	mov    0x176b90(%rip),%rax        # 270038 <_DYNAMIC+0x3f8>
   f94a8:	48 89 44 24 48       	mov    %rax,0x48(%rsp)
   f94ad:	48 c7 44 24 50 3b 10 	movq   $0x103b,0x50(%rsp)
   f94b4:	00 00 
   f94b6:	48 8b 05 83 6b 17 00 	mov    0x176b83(%rip),%rax        # 270040 <_DYNAMIC+0x400>
   f94bd:	48 89 44 24 58       	mov    %rax,0x58(%rsp)
   f94c2:	48 c7 44 24 60 4f 14 	movq   $0x144f,0x60(%rsp)
   f94c9:	00 00 
   f94cb:	c7 44 24 68 3a 10 00 	movl   $0x103a,0x68(%rsp)
   f94d2:	00 
   f94d3:	66 c7 44 24 6c 0a 01 	movw   $0x10a,0x6c(%rsp)
   f94da:	48 89 e7             	mov    %rsp,%rdi
   f94dd:	4c 89 ee             	mov    %r13,%rsi
   f94e0:	4c 89 f2             	mov    %r14,%rdx
   f94e3:	48 89 d9             	mov    %rbx,%rcx
   f94e6:	ff 15 24 6c 17 00    	call   *0x176c24(%rip)        # 270110 <_DYNAMIC+0x4d0>
   f94ec:	83 3c 24 01          	cmpl   $0x1,(%rsp)
   f94f0:	0f 85 bc 03 00 00    	jne    f98b2 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4c2>
   f94f6:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   f94fb:	4c 8b 44 24 10       	mov    0x10(%rsp),%r8
   f9500:	4c 39 c0             	cmp    %r8,%rax
   f9503:	0f 85 47 ff ff ff    	jne    f9450 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x60>
   f9509:	49 39 c4             	cmp    %rax,%r12
   f950c:	0f 95 c1             	setne  %cl
   f950f:	40 f6 d5             	not    %bpl
   f9512:	40 08 cd             	or     %cl,%bpl
   f9515:	40 f6 c5 01          	test   $0x1,%bpl
   f9519:	0f 85 d1 01 00 00    	jne    f96f0 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x300>
   f951f:	49 39 dc             	cmp    %rbx,%r12
   f9522:	0f 83 8a 03 00 00    	jae    f98b2 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4c2>
   f9528:	43 0f b6 04 26       	movzbl (%r14,%r12,1),%eax
   f952d:	41 b8 01 00 00 00    	mov    $0x1,%r8d
   f9533:	84 c0                	test   %al,%al
   f9535:	79 19                	jns    f9550 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x160>
   f9537:	41 b8 04 00 00 00    	mov    $0x4,%r8d
   f953d:	3c ef                	cmp    $0xef,%al
   f953f:	77 0f                	ja     f9550 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x160>
   f9541:	3c e0                	cmp    $0xe0,%al
   f9543:	41 b8 02 00 00 00    	mov    $0x2,%r8d
   f9549:	49 83 d8 ff          	sbb    $0xffffffffffffffff,%r8
   f954d:	0f 1f 00             	nopl   (%rax)
   f9550:	3c e0                	cmp    $0xe0,%al
   f9552:	bd 02 00 00 00       	mov    $0x2,%ebp
   f9557:	48 83 dd ff          	sbb    $0xffffffffffffffff,%rbp
   f955b:	3c f0                	cmp    $0xf0,%al
   f955d:	b9 04 00 00 00       	mov    $0x4,%ecx
   f9562:	48 0f 43 e9          	cmovae %rcx,%rbp
   f9566:	84 c0                	test   %al,%al
   f9568:	b8 01 00 00 00       	mov    $0x1,%eax
   f956d:	48 0f 49 e8          	cmovns %rax,%rbp
   f9571:	4d 01 e0             	add    %r12,%r8
   f9574:	48 8b 05 a5 6a 17 00 	mov    0x176aa5(%rip),%rax        # 270020 <_DYNAMIC+0x3e0>
   f957b:	48 89 44 24 18       	mov    %rax,0x18(%rsp)
   f9580:	48 c7 44 24 20 3b 10 	movq   $0x103b,0x20(%rsp)
   f9587:	00 00 
   f9589:	48 8b 05 98 6a 17 00 	mov    0x176a98(%rip),%rax        # 270028 <_DYNAMIC+0x3e8>
   f9590:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   f9595:	48 c7 44 24 30 3b 10 	movq   $0x103b,0x30(%rsp)
   f959c:	00 00 
   f959e:	48 8b 05 8b 6a 17 00 	mov    0x176a8b(%rip),%rax        # 270030 <_DYNAMIC+0x3f0>
   f95a5:	48 89 44 24 38       	mov    %rax,0x38(%rsp)
   f95aa:	48 c7 44 24 40 3b 10 	movq   $0x103b,0x40(%rsp)
   f95b1:	00 00 
   f95b3:	48 8b 05 7e 6a 17 00 	mov    0x176a7e(%rip),%rax        # 270038 <_DYNAMIC+0x3f8>
   f95ba:	48 89 44 24 48       	mov    %rax,0x48(%rsp)
   f95bf:	48 c7 44 24 50 3b 10 	movq   $0x103b,0x50(%rsp)
   f95c6:	00 00 
   f95c8:	48 8b 05 71 6a 17 00 	mov    0x176a71(%rip),%rax        # 270040 <_DYNAMIC+0x400>
   f95cf:	48 89 44 24 58       	mov    %rax,0x58(%rsp)
   f95d4:	48 c7 44 24 60 4f 14 	movq   $0x144f,0x60(%rsp)
   f95db:	00 00 
   f95dd:	c7 44 24 68 3a 10 00 	movl   $0x103a,0x68(%rsp)
   f95e4:	00 
   f95e5:	66 c7 44 24 6c 0a 01 	movw   $0x10a,0x6c(%rsp)
   f95ec:	48 89 e7             	mov    %rsp,%rdi
   f95ef:	4c 89 ee             	mov    %r13,%rsi
   f95f2:	4c 89 f2             	mov    %r14,%rdx
   f95f5:	48 89 d9             	mov    %rbx,%rcx
   f95f8:	ff 15 12 6b 17 00    	call   *0x176b12(%rip)        # 270110 <_DYNAMIC+0x4d0>
   f95fe:	83 3c 24 01          	cmpl   $0x1,(%rsp)
   f9602:	0f 85 aa 02 00 00    	jne    f98b2 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4c2>
   f9608:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   f960d:	4c 8b 44 24 10       	mov    0x10(%rsp),%r8
   f9612:	4c 39 c0             	cmp    %r8,%rax
   f9615:	0f 85 35 fe ff ff    	jne    f9450 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x60>
   f961b:	49 39 c4             	cmp    %rax,%r12
   f961e:	0f 85 cc 00 00 00    	jne    f96f0 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x300>
   f9624:	4c 01 e5             	add    %r12,%rbp
   f9627:	66 0f 1f 84 00 00 00 	nopw   0x0(%rax,%rax,1)
   f962e:	00 00 
   f9630:	48 8b 05 e9 69 17 00 	mov    0x1769e9(%rip),%rax        # 270020 <_DYNAMIC+0x3e0>
   f9637:	48 89 44 24 18       	mov    %rax,0x18(%rsp)
   f963c:	48 c7 44 24 20 3b 10 	movq   $0x103b,0x20(%rsp)
   f9643:	00 00 
   f9645:	48 8b 05 dc 69 17 00 	mov    0x1769dc(%rip),%rax        # 270028 <_DYNAMIC+0x3e8>
   f964c:	48 89 44 24 28       	mov    %rax,0x28(%rsp)
   f9651:	48 c7 44 24 30 3b 10 	movq   $0x103b,0x30(%rsp)
   f9658:	00 00 
   f965a:	48 8b 05 cf 69 17 00 	mov    0x1769cf(%rip),%rax        # 270030 <_DYNAMIC+0x3f0>
   f9661:	48 89 44 24 38       	mov    %rax,0x38(%rsp)
   f9666:	48 c7 44 24 40 3b 10 	movq   $0x103b,0x40(%rsp)
   f966d:	00 00 
   f966f:	48 8b 05 c2 69 17 00 	mov    0x1769c2(%rip),%rax        # 270038 <_DYNAMIC+0x3f8>
   f9676:	48 89 44 24 48       	mov    %rax,0x48(%rsp)
   f967b:	48 c7 44 24 50 3b 10 	movq   $0x103b,0x50(%rsp)
   f9682:	00 00 
   f9684:	48 8b 05 b5 69 17 00 	mov    0x1769b5(%rip),%rax        # 270040 <_DYNAMIC+0x400>
   f968b:	48 89 44 24 58       	mov    %rax,0x58(%rsp)
   f9690:	48 c7 44 24 60 4f 14 	movq   $0x144f,0x60(%rsp)
   f9697:	00 00 
   f9699:	c7 44 24 68 3a 10 00 	movl   $0x103a,0x68(%rsp)
   f96a0:	00 
   f96a1:	66 c7 44 24 6c 0a 01 	movw   $0x10a,0x6c(%rsp)
   f96a8:	48 89 e7             	mov    %rsp,%rdi
   f96ab:	4c 89 ee             	mov    %r13,%rsi
   f96ae:	4c 89 f2             	mov    %r14,%rdx
   f96b1:	48 89 d9             	mov    %rbx,%rcx
   f96b4:	49 89 e8             	mov    %rbp,%r8
   f96b7:	ff 15 53 6a 17 00    	call   *0x176a53(%rip)        # 270110 <_DYNAMIC+0x4d0>
   f96bd:	83 3c 24 01          	cmpl   $0x1,(%rsp)
   f96c1:	0f 85 eb 01 00 00    	jne    f98b2 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4c2>
   f96c7:	48 8b 44 24 08       	mov    0x8(%rsp),%rax
   f96cc:	4c 8b 44 24 10       	mov    0x10(%rsp),%r8
   f96d1:	4c 39 c0             	cmp    %r8,%rax
   f96d4:	0f 85 76 fd ff ff    	jne    f9450 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x60>
   f96da:	49 39 c4             	cmp    %rax,%r12
   f96dd:	0f 84 4d ff ff ff    	je     f9630 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x240>
   f96e3:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   f96ea:	84 00 00 00 00 00 
   f96f0:	49 ff c7             	inc    %r15
   f96f3:	48 39 d8             	cmp    %rbx,%rax
   f96f6:	0f 83 b6 01 00 00    	jae    f98b2 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4c2>
   f96fc:	41 0f b6 0c 06       	movzbl (%r14,%rax,1),%ecx
   f9701:	41 b8 01 00 00 00    	mov    $0x1,%r8d
   f9707:	84 c9                	test   %cl,%cl
   f9709:	79 25                	jns    f9730 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x340>
   f970b:	41 b8 04 00 00 00    	mov    $0x4,%r8d
   f9711:	80 f9 ef             	cmp    $0xef,%cl
   f9714:	77 1a                	ja     f9730 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x340>
   f9716:	80 f9 e0             	cmp    $0xe0,%cl
   f9719:	41 b8 02 00 00 00    	mov    $0x2,%r8d
   f971f:	49 83 d8 ff          	sbb    $0xffffffffffffffff,%r8
   f9723:	66 66 66 66 2e 0f 1f 	data16 data16 data16 cs nopw 0x0(%rax,%rax,1)
   f972a:	84 00 00 00 00 00 
   f9730:	49 01 c0             	add    %rax,%r8
   f9733:	40 b5 01             	mov    $0x1,%bpl
   f9736:	49 89 c4             	mov    %rax,%r12
   f9739:	e9 24 fd ff ff       	jmp    f9462 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x72>
   f973e:	48 85 db             	test   %rbx,%rbx
   f9741:	74 10                	je     f9753 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x363>
   f9743:	48 83 fb 04          	cmp    $0x4,%rbx
   f9747:	73 12                	jae    f975b <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x36b>
   f9749:	31 c0                	xor    %eax,%eax
   f974b:	45 31 ff             	xor    %r15d,%r15d
   f974e:	e9 47 01 00 00       	jmp    f989a <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4aa>
   f9753:	45 31 ff             	xor    %r15d,%r15d
   f9756:	e9 54 01 00 00       	jmp    f98af <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4bf>
   f975b:	48 83 fb 10          	cmp    $0x10,%rbx
   f975f:	73 0a                	jae    f976b <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x37b>
   f9761:	31 c0                	xor    %eax,%eax
   f9763:	45 31 ff             	xor    %r15d,%r15d
   f9766:	e9 cb 00 00 00       	jmp    f9836 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x446>
   f976b:	48 89 d8             	mov    %rbx,%rax
   f976e:	48 83 e0 f0          	and    $0xfffffffffffffff0,%rax
   f9772:	c5 f9 ef c0          	vpxor  %xmm0,%xmm0,%xmm0
   f9776:	31 c9                	xor    %ecx,%ecx
   f9778:	c4 e2 79 58 0d df e7 	vpbroadcastd -0xb1821(%rip),%xmm1        # 47f60 <GCC_except_table142+0x7a1c>
   f977f:	f4 ff 
   f9781:	c4 e2 7d 59 15 66 fb 	vpbroadcastq -0xb049a(%rip),%ymm2        # 492f0 <GCC_except_table142+0x8dac>
   f9788:	f4 ff 
   f978a:	c5 e1 ef db          	vpxor  %xmm3,%xmm3,%xmm3
   f978e:	c5 d9 ef e4          	vpxor  %xmm4,%xmm4,%xmm4
   f9792:	c5 d1 ef ed          	vpxor  %xmm5,%xmm5,%xmm5
   f9796:	66 2e 0f 1f 84 00 00 	cs nopw 0x0(%rax,%rax,1)
   f979d:	00 00 00 
   f97a0:	c4 c1 79 6e 34 0e    	vmovd  (%r14,%rcx,1),%xmm6
   f97a6:	c4 c1 79 6e 7c 0e 04 	vmovd  0x4(%r14,%rcx,1),%xmm7
   f97ad:	c4 41 79 6e 44 0e 08 	vmovd  0x8(%r14,%rcx,1),%xmm8
   f97b4:	c4 41 79 6e 4c 0e 0c 	vmovd  0xc(%r14,%rcx,1),%xmm9
   f97bb:	c5 c9 64 f1          	vpcmpgtb %xmm1,%xmm6,%xmm6
   f97bf:	c4 e2 7d 32 f6       	vpmovzxbq %xmm6,%ymm6
   f97c4:	c5 cd db f2          	vpand  %ymm2,%ymm6,%ymm6
   f97c8:	c5 fd d4 c6          	vpaddq %ymm6,%ymm0,%ymm0
   f97cc:	c5 c1 64 f1          	vpcmpgtb %xmm1,%xmm7,%xmm6
   f97d0:	c4 e2 7d 32 f6       	vpmovzxbq %xmm6,%ymm6
   f97d5:	c5 cd db f2          	vpand  %ymm2,%ymm6,%ymm6
   f97d9:	c5 e5 d4 de          	vpaddq %ymm6,%ymm3,%ymm3
   f97dd:	c5 b9 64 f1          	vpcmpgtb %xmm1,%xmm8,%xmm6
   f97e1:	c4 e2 7d 32 f6       	vpmovzxbq %xmm6,%ymm6
   f97e6:	c5 cd db f2          	vpand  %ymm2,%ymm6,%ymm6
   f97ea:	c5 dd d4 e6          	vpaddq %ymm6,%ymm4,%ymm4
   f97ee:	c5 b1 64 f1          	vpcmpgtb %xmm1,%xmm9,%xmm6
   f97f2:	c4 e2 7d 32 f6       	vpmovzxbq %xmm6,%ymm6
   f97f7:	c5 cd db f2          	vpand  %ymm2,%ymm6,%ymm6
   f97fb:	c5 d5 d4 ee          	vpaddq %ymm6,%ymm5,%ymm5
   f97ff:	48 83 c1 10          	add    $0x10,%rcx
   f9803:	48 39 c8             	cmp    %rcx,%rax
   f9806:	75 98                	jne    f97a0 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x3b0>
   f9808:	c5 e5 d4 c0          	vpaddq %ymm0,%ymm3,%ymm0
   f980c:	c5 dd d4 c0          	vpaddq %ymm0,%ymm4,%ymm0
   f9810:	c5 d5 d4 c0          	vpaddq %ymm0,%ymm5,%ymm0
   f9814:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   f981a:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   f981e:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   f9823:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   f9827:	c4 c1 f9 7e c7       	vmovq  %xmm0,%r15
   f982c:	48 39 c3             	cmp    %rax,%rbx
   f982f:	74 7e                	je     f98af <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4bf>
   f9831:	f6 c3 0c             	test   $0xc,%bl
   f9834:	74 64                	je     f989a <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4aa>
   f9836:	48 89 c1             	mov    %rax,%rcx
   f9839:	48 89 d8             	mov    %rbx,%rax
   f983c:	48 83 e0 fc          	and    $0xfffffffffffffffc,%rax
   f9840:	c4 c1 f9 6e c7       	vmovq  %r15,%xmm0
   f9845:	c4 e2 79 58 0d 12 e7 	vpbroadcastd -0xb18ee(%rip),%xmm1        # 47f60 <GCC_except_table142+0x7a1c>
   f984c:	f4 ff 
   f984e:	c4 e2 7d 59 15 99 fa 	vpbroadcastq -0xb0567(%rip),%ymm2        # 492f0 <GCC_except_table142+0x8dac>
   f9855:	f4 ff 
   f9857:	66 0f 1f 84 00 00 00 	nopw   0x0(%rax,%rax,1)
   f985e:	00 00 
   f9860:	c4 c1 79 6e 1c 0e    	vmovd  (%r14,%rcx,1),%xmm3
   f9866:	c5 e1 64 d9          	vpcmpgtb %xmm1,%xmm3,%xmm3
   f986a:	c4 e2 7d 32 db       	vpmovzxbq %xmm3,%ymm3
   f986f:	c5 e5 db da          	vpand  %ymm2,%ymm3,%ymm3
   f9873:	c5 fd d4 c3          	vpaddq %ymm3,%ymm0,%ymm0
   f9877:	48 83 c1 04          	add    $0x4,%rcx
   f987b:	48 39 c8             	cmp    %rcx,%rax
   f987e:	75 e0                	jne    f9860 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x470>
   f9880:	c4 e3 7d 39 c1 01    	vextracti128 $0x1,%ymm0,%xmm1
   f9886:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   f988a:	c5 f9 70 c8 ee       	vpshufd $0xee,%xmm0,%xmm1
   f988f:	c5 f9 d4 c1          	vpaddq %xmm1,%xmm0,%xmm0
   f9893:	c4 c1 f9 7e c7       	vmovq  %xmm0,%r15
   f9898:	eb 10                	jmp    f98aa <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4ba>
   f989a:	31 c9                	xor    %ecx,%ecx
   f989c:	41 80 3c 06 c0       	cmpb   $0xc0,(%r14,%rax,1)
   f98a1:	0f 9d c1             	setge  %cl
   f98a4:	49 01 cf             	add    %rcx,%r15
   f98a7:	48 ff c0             	inc    %rax
   f98aa:	48 39 c3             	cmp    %rax,%rbx
   f98ad:	75 eb                	jne    f989a <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4aa>
   f98af:	49 ff c7             	inc    %r15
   f98b2:	64 48 8b 04 25 28 00 	mov    %fs:0x28,%rax
   f98b9:	00 00 
   f98bb:	48 3b 44 24 70       	cmp    0x70(%rsp),%rax
   f98c0:	75 15                	jne    f98d7 <<regexity_focused_instructions::Focused as regexity::regex::Regex>::count::<&str>+0x4e7>
   f98c2:	4c 89 f8             	mov    %r15,%rax
   f98c5:	48 83 c4 78          	add    $0x78,%rsp
   f98c9:	5b                   	pop    %rbx
   f98ca:	41 5c                	pop    %r12
   f98cc:	41 5d                	pop    %r13
   f98ce:	41 5e                	pop    %r14
   f98d0:	41 5f                	pop    %r15
   f98d2:	5d                   	pop    %rbp
   f98d3:	c5 f8 77             	vzeroupper
   f98d6:	c3                   	ret
   f98d7:	c5 f8 77             	vzeroupper
   f98da:	e8 e1 d7 14 00       	call   2470c0 <__stack_chk_fail@plt>

Disassembly of section .init:

Disassembly of section .fini:

Disassembly of section .plt:
