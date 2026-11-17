
void FUN_6f1071d0(void)

{
  int *piVar1;
  int iVar2;
  int in_ECX;
  int iVar3;
  bool bVar4;
  
  piVar1 = (int *)(in_ECX + 0x538);
  *piVar1 = *piVar1 + 1;
  if (*piVar1 == 0) {
    *(undefined4 *)(in_ECX + 0x538) = 0x400;
  }
  FUN_6f113a60();
  iVar2 = *(int *)(in_ECX + 0x38c);
  while (iVar2 != 0) {
    iVar2 = *(int *)(iVar2 + 8);
    FUN_6f118970();
  }
  if (*(int *)(in_ECX + 0x38c) != 0) {
    iVar2 = *(int *)(in_ECX + 0x3b8);
    while (iVar2 != 0) {
      piVar1 = (int *)(iVar2 + 0x7c);
      iVar2 = *(int *)(iVar2 + 8);
      if (*piVar1 != 0) {
        FUN_6f11a940();
      }
    }
  }
  iVar2 = *(int *)(in_ECX + 0x3b8);
  while (iVar2 != 0) {
    iVar2 = *(int *)(iVar2 + 8);
    FUN_6f1188a0();
  }
  iVar2 = *(int *)(in_ECX + 0x440);
  while (iVar2 != 0) {
    iVar2 = *(int *)(iVar2 + 8);
    FUN_6f11cd10();
  }
  *(int *)(in_ECX + 0x53c) = *(int *)(in_ECX + 0x53c) + 1;
  if (1 < *(uint *)(in_ECX + 0x53c)) {
    *(undefined4 *)(in_ECX + 0x53c) = 0;
  }
  iVar2 = *(int *)(in_ECX + 0x51c);
  iVar3 = *(int *)(in_ECX + 0x53c);
  while (iVar2 != 0) {
    iVar2 = *(int *)(iVar2 + 8);
    bVar4 = iVar3 == 0;
    iVar3 = iVar3 + -1;
    if (bVar4) {
      FUN_6f11ca40(in_ECX + 0x540);
      iVar3 = 1;
    }
  }
  return;
}

