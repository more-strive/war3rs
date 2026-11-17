
void FUN_6f2848d0(void)

{
  int iVar1;
  char *pcVar2;
  undefined4 uVar3;
  int *piVar4;
  int in_ECX;
  undefined4 local_8c;
  
  FUN_6f281680();
  FUN_6f30f9a0(*(undefined4 *)(in_ECX + 0x10));
  FUN_6f30f9a0(*(undefined4 *)(in_ECX + 0x10));
  FUN_6f30da70();
  FUN_6f283400();
  iVar1 = FUN_6f2821f0();
  if (iVar1 == 0) goto LAB_6f284aee;
  pcVar2 = (char *)FUN_6f1c62b0();
  if (((pcVar2 == (char *)0x0) || (*pcVar2 == '\0')) ||
     (iVar1 = Ordinal_289(0,pcVar2,1), iVar1 == 0)) {
LAB_6f284ab4:
    FUN_6f2816b0();
    uVar3 = 0;
    FUN_6f2c0920(0);
    piVar4 = (int *)FUN_6f0ca020(uVar3);
    (**(code **)(*piVar4 + 0xd4))();
    iVar1 = FUN_6f2c10f0();
    if (iVar1 != 0) {
      FUN_6f2ee740();
    }
    uVar3 = *(undefined4 *)(in_ECX + 0x10);
  }
  else {
    uVar3 = FUN_6f2f20e0();
    iVar1 = FUN_6f1ce0f0(0,uVar3);
    if (iVar1 == 0) goto LAB_6f284ab4;
    uVar3 = FUN_6f2f20e0();
    iVar1 = FUN_6f1ce170(0,uVar3);
    if (iVar1 == 0) goto LAB_6f284ab4;
    FUN_6f051310(pcVar2);
    FUN_6f2e9790();
    FUN_6f2e6520();
    iVar1 = FUN_6f1c5bb0(local_8c & 0x80000);
    if (iVar1 != 0) {
      FUN_6f280340();
      FUN_6f2816b0();
      FUN_6f30ed20(0,*(undefined4 *)(in_ECX + 0x10));
      FUN_6f771125();
      return;
    }
    FUN_6f2816b0();
    uVar3 = 0;
    FUN_6f2c0920(0);
    piVar4 = (int *)FUN_6f0ca020(uVar3);
    (**(code **)(*piVar4 + 0xd4))();
    iVar1 = FUN_6f2c10f0();
    if (iVar1 != 0) {
      FUN_6f2ee740();
    }
    uVar3 = *(undefined4 *)(in_ECX + 0x10);
  }
  FUN_6f30e9c0(uVar3);
LAB_6f284aee:
  FUN_6f771125();
  return;
}

